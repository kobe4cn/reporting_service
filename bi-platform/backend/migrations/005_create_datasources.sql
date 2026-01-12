-- Migration: 005_create_datasources
-- Description: 创建数据源和连接配置表

-- 启用必要的扩展
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- 数据源表
CREATE TABLE IF NOT EXISTS datasource.datasources (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    type VARCHAR(50) NOT NULL CHECK (type IN (
        'postgresql', 'mysql', 'sqlserver', 'oracle',
        'bigquery', 'snowflake', 'clickhouse', 'duckdb',
        'csv', 'excel', 'parquet'
    )),
    connection_config JSONB NOT NULL,
    connection_test_result JSONB,
    last_tested_at TIMESTAMP WITH TIME ZONE,
    status VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'inactive', 'error')),
    tables JSONB DEFAULT '[]',
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_by UUID,
);

CREATE INDEX idx_datasources_tenant_id ON datasource.datasources(tenant_id);
CREATE INDEX idx_datasources_type ON datasource.datasources(type);
CREATE INDEX idx_datasources_status ON datasource.datasources(status);
CREATE INDEX idx_datasources_name ON datasource.datasources(name);

-- 数据源连接表
CREATE TABLE IF NOT EXISTS datasource.datasource_connections (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    datasource_id UUID NOT NULL REFERENCES datasource.datasources(id) ON DELETE CASCADE,
    pool_name VARCHAR(100) NOT NULL,
    pool_size INTEGER DEFAULT 10 CHECK (pool_size > 0),
    max_connections INTEGER DEFAULT 20,
    min_connections INTEGER DEFAULT 1,
    connection_timeout_ms INTEGER DEFAULT 30000,
    idle_timeout_ms INTEGER DEFAULT 600000,
    max_lifetime_ms INTEGER DEFAULT 1800000,
    is_active BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
);

CREATE INDEX idx_connections_datasource_id ON datasource.datasource_connections(datasource_id);

COMMENT ON TABLE datasource.datasources IS '数据源配置表，存储所有外部数据源的连接信息';
COMMENT ON TABLE datasource.datasource_connections IS '连接池配置表，管理数据源连接池';
COMMENT ON COLUMN datasource.datasources.connection_config IS '连接配置 JSON，包含 host、port、database 等敏感信息';
COMMENT ON COLUMN datasource.datasources.tables IS '该数据源可用的表列表元数据';
