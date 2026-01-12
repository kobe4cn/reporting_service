-- Migration: 003_create_tenant_schema_template
-- Description: 租户专属 schema 模板，为每个新租户创建时执行

-- 此文件作为模板，实际执行时需要替换 {{tenant_id}} 占位符
-- 创建租户 schema: CREATE SCHEMA tenant_{{tenant_id}};

-- 以下是在每个租户 schema 中创建的表

-- 函数: 创建租户 schema 及其所有表
CREATE OR REPLACE FUNCTION system.create_tenant_schema(p_tenant_id UUID)
RETURNS VOID AS $$
DECLARE
    schema_name TEXT := 'tenant_' || REPLACE(p_tenant_id::TEXT, '-', '_');
BEGIN
    -- 创建 schema
    EXECUTE format('CREATE SCHEMA IF NOT EXISTS %I', schema_name);

    -- 数据源表
    EXECUTE format('
        CREATE TABLE IF NOT EXISTS %I.datasources (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            name VARCHAR(255) NOT NULL,
            description TEXT,
            type VARCHAR(50) NOT NULL,
            connection_config JSONB NOT NULL,
            credentials_encrypted TEXT,
            status VARCHAR(20) NOT NULL DEFAULT ''pending'',
            last_sync_at TIMESTAMP WITH TIME ZONE,
            sync_schedule VARCHAR(100),
            metadata JSONB DEFAULT ''{}'',
            created_by UUID,
            created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
            deleted_at TIMESTAMP WITH TIME ZONE
        )', schema_name);

    -- 数据集表
    EXECUTE format('
        CREATE TABLE IF NOT EXISTS %I.datasets (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            datasource_id UUID NOT NULL,
            name VARCHAR(255) NOT NULL,
            description TEXT,
            schema_definition JSONB NOT NULL,
            query_definition JSONB,
            refresh_schedule VARCHAR(100),
            cache_ttl INTEGER DEFAULT 3600,
            status VARCHAR(20) NOT NULL DEFAULT ''draft'',
            version INTEGER NOT NULL DEFAULT 1,
            created_by UUID,
            created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
            deleted_at TIMESTAMP WITH TIME ZONE
        )', schema_name);

    -- 仪表板表
    EXECUTE format('
        CREATE TABLE IF NOT EXISTS %I.dashboards (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            name VARCHAR(255) NOT NULL,
            description TEXT,
            layout JSONB NOT NULL DEFAULT ''[]'',
            settings JSONB DEFAULT ''{}'',
            theme VARCHAR(50) DEFAULT ''default'',
            status VARCHAR(20) NOT NULL DEFAULT ''draft'',
            is_template BOOLEAN NOT NULL DEFAULT false,
            version INTEGER NOT NULL DEFAULT 1,
            published_at TIMESTAMP WITH TIME ZONE,
            created_by UUID,
            created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
            deleted_at TIMESTAMP WITH TIME ZONE
        )', schema_name);

    -- 仪表板组件表
    EXECUTE format('
        CREATE TABLE IF NOT EXISTS %I.dashboard_widgets (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            dashboard_id UUID NOT NULL,
            dataset_id UUID,
            type VARCHAR(50) NOT NULL,
            title VARCHAR(255),
            config JSONB NOT NULL DEFAULT ''{}'',
            position JSONB NOT NULL,
            created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
        )', schema_name);

    -- 报表表
    EXECUTE format('
        CREATE TABLE IF NOT EXISTS %I.reports (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            name VARCHAR(255) NOT NULL,
            description TEXT,
            type VARCHAR(50) NOT NULL DEFAULT ''adhoc'',
            query_definition JSONB NOT NULL,
            format VARCHAR(20) NOT NULL DEFAULT ''pdf'',
            schedule JSONB,
            recipients JSONB DEFAULT ''[]'',
            status VARCHAR(20) NOT NULL DEFAULT ''draft'',
            last_run_at TIMESTAMP WITH TIME ZONE,
            last_run_status VARCHAR(20),
            created_by UUID,
            created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
            deleted_at TIMESTAMP WITH TIME ZONE
        )', schema_name);

    -- 报表执行历史表
    EXECUTE format('
        CREATE TABLE IF NOT EXISTS %I.report_executions (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            report_id UUID NOT NULL,
            status VARCHAR(20) NOT NULL,
            output_url TEXT,
            error_message TEXT,
            execution_time_ms INTEGER,
            row_count INTEGER,
            started_at TIMESTAMP WITH TIME ZONE NOT NULL,
            completed_at TIMESTAMP WITH TIME ZONE,
            triggered_by UUID
        )', schema_name);

    -- 权限表
    EXECUTE format('
        CREATE TABLE IF NOT EXISTS %I.permissions (
            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
            user_id UUID NOT NULL,
            resource_type VARCHAR(50) NOT NULL,
            resource_id UUID NOT NULL,
            permission VARCHAR(50) NOT NULL,
            granted_by UUID,
            created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
        )', schema_name);

    -- 创建索引
    EXECUTE format('CREATE INDEX IF NOT EXISTS idx_datasources_type ON %I.datasources(type)', schema_name);
    EXECUTE format('CREATE INDEX IF NOT EXISTS idx_datasources_status ON %I.datasources(status)', schema_name);
    EXECUTE format('CREATE INDEX IF NOT EXISTS idx_datasets_datasource_id ON %I.datasets(datasource_id)', schema_name);
    EXECUTE format('CREATE INDEX IF NOT EXISTS idx_datasets_status ON %I.datasets(status)', schema_name);
    EXECUTE format('CREATE INDEX IF NOT EXISTS idx_dashboards_status ON %I.dashboards(status)', schema_name);
    EXECUTE format('CREATE INDEX IF NOT EXISTS idx_dashboard_widgets_dashboard_id ON %I.dashboard_widgets(dashboard_id)', schema_name);
    EXECUTE format('CREATE INDEX IF NOT EXISTS idx_reports_type ON %I.reports(type)', schema_name);
    EXECUTE format('CREATE INDEX IF NOT EXISTS idx_reports_status ON %I.reports(status)', schema_name);
    EXECUTE format('CREATE INDEX IF NOT EXISTS idx_report_executions_report_id ON %I.report_executions(report_id)', schema_name);
    EXECUTE format('CREATE INDEX IF NOT EXISTS idx_permissions_user_id ON %I.permissions(user_id)', schema_name);
    EXECUTE format('CREATE INDEX IF NOT EXISTS idx_permissions_resource ON %I.permissions(resource_type, resource_id)', schema_name);

    RAISE NOTICE 'Created tenant schema: %', schema_name;
END;
$$ LANGUAGE plpgsql;

-- 函数: 删除租户 schema
CREATE OR REPLACE FUNCTION system.drop_tenant_schema(p_tenant_id UUID)
RETURNS VOID AS $$
DECLARE
    schema_name TEXT := 'tenant_' || REPLACE(p_tenant_id::TEXT, '-', '_');
BEGIN
    EXECUTE format('DROP SCHEMA IF EXISTS %I CASCADE', schema_name);
    RAISE NOTICE 'Dropped tenant schema: %', schema_name;
END;
$$ LANGUAGE plpgsql;

-- 注释
COMMENT ON FUNCTION system.create_tenant_schema(UUID) IS '为新租户创建专属数据库 schema 和所有必要的表';
COMMENT ON FUNCTION system.drop_tenant_schema(UUID) IS '删除租户的数据库 schema（用于租户删除或数据清理）';
