-- Migration: 005_create_datasources
-- Description: 创建数据源表 - 与 SeaORM 模型对应

-- 启用必要的扩展
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- 数据源表 (与 datasource-service/src/models.rs 中的 datasource::Model 对应)
CREATE TABLE IF NOT EXISTS datasources (
    id VARCHAR(255) PRIMARY KEY,
    tenant_id VARCHAR(255) NOT NULL,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    source_type VARCHAR(50) NOT NULL,
    connection_config JSONB NOT NULL,
    status VARCHAR(32) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'connected', 'disconnected', 'error')),
    last_sync_at TIMESTAMP WITH TIME ZONE,
    last_test_at TIMESTAMP WITH TIME ZONE,
    last_error TEXT,
    created_by VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    deleted_at TIMESTAMP WITH TIME ZONE
);

CREATE INDEX IF NOT EXISTS idx_datasources_tenant_id ON datasources(tenant_id);
CREATE INDEX IF NOT EXISTS idx_datasources_source_type ON datasources(source_type);
CREATE INDEX IF NOT EXISTS idx_datasources_status ON datasources(status);
CREATE INDEX IF NOT EXISTS idx_datasources_name ON datasources(name);
CREATE INDEX IF NOT EXISTS idx_datasources_deleted_at ON datasources(deleted_at);

-- Schema 元数据表
CREATE TABLE IF NOT EXISTS schema_metadata (
    id VARCHAR(255) PRIMARY KEY,
    datasource_id VARCHAR(255) NOT NULL REFERENCES datasources(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    is_system BOOLEAN DEFAULT FALSE,
    synced_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_schema_metadata_datasource_id ON schema_metadata(datasource_id);

-- 表元数据表
CREATE TABLE IF NOT EXISTS table_metadata (
    id VARCHAR(255) PRIMARY KEY,
    datasource_id VARCHAR(255) NOT NULL REFERENCES datasources(id) ON DELETE CASCADE,
    schema_name VARCHAR(255) NOT NULL,
    name VARCHAR(255) NOT NULL,
    table_type VARCHAR(50) NOT NULL,
    row_count BIGINT,
    comment TEXT,
    synced_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_table_metadata_datasource_id ON table_metadata(datasource_id);
CREATE INDEX IF NOT EXISTS idx_table_metadata_schema_name ON table_metadata(schema_name);

-- 列元数据表
CREATE TABLE IF NOT EXISTS column_metadata (
    id VARCHAR(255) PRIMARY KEY,
    table_id VARCHAR(255) NOT NULL REFERENCES table_metadata(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    ordinal_position INTEGER NOT NULL,
    data_type VARCHAR(100) NOT NULL,
    character_max_length BIGINT,
    numeric_precision INTEGER,
    numeric_scale INTEGER,
    nullable BOOLEAN DEFAULT TRUE,
    default_value TEXT,
    is_primary_key BOOLEAN DEFAULT FALSE,
    is_foreign_key BOOLEAN DEFAULT FALSE,
    comment TEXT,
    synced_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_column_metadata_table_id ON column_metadata(table_id);

-- 同步历史表
CREATE TABLE IF NOT EXISTS sync_history (
    id VARCHAR(255) PRIMARY KEY,
    datasource_id VARCHAR(255) NOT NULL REFERENCES datasources(id) ON DELETE CASCADE,
    status VARCHAR(32) NOT NULL CHECK (status IN ('running', 'completed', 'failed')),
    schemas_synced INTEGER DEFAULT 0,
    tables_synced INTEGER DEFAULT 0,
    columns_synced INTEGER DEFAULT 0,
    started_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    completed_at TIMESTAMP WITH TIME ZONE,
    error_message TEXT
);

CREATE INDEX IF NOT EXISTS idx_sync_history_datasource_id ON sync_history(datasource_id);
CREATE INDEX IF NOT EXISTS idx_sync_history_status ON sync_history(status);

COMMENT ON TABLE datasources IS '数据源配置表，存储所有外部数据源的连接信息';
COMMENT ON TABLE schema_metadata IS 'Schema 元数据表，存储数据源中的数据库 schema 信息';
COMMENT ON TABLE table_metadata IS '表元数据表，存储数据源中的表结构信息';
COMMENT ON TABLE column_metadata IS '列元数据表，存储表的列信息';
COMMENT ON TABLE sync_history IS '同步历史表，记录元数据同步的历史';
COMMENT ON COLUMN datasources.connection_config IS '连接配置 JSON，包含 host、port、database 等敏感信息';
