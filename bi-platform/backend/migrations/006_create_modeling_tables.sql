-- Migration: 006_create_modeling_tables
-- Description: 创建建模服务相关表（数据集、字段、关系、指标）

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- 创建 modeling schema
CREATE SCHEMA IF NOT EXISTS modeling;

-- 数据集表
CREATE TABLE IF NOT EXISTS modeling.datasets (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    datasource_id VARCHAR(255) REFERENCES datasources(id) ON DELETE SET NULL,
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL,
    description TEXT,
    connection_config JSONB,
    table_name VARCHAR(255),
    fields JSONB DEFAULT '[]',
    relationships JSONB DEFAULT '[]',
    metrics JSONB DEFAULT '[]',
    status VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'inactive', 'archived')),
    owner_id UUID,
    row_count_estimate INTEGER,
    last_synced_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_by UUID,
    updated_by UUID,
    UNIQUE(tenant_id, slug)
);

CREATE INDEX idx_datasets_tenant_id ON modeling.datasets(tenant_id);
CREATE INDEX idx_datasets_datasource_id ON modeling.datasets(datasource_id);
CREATE INDEX idx_datasets_status ON modeling.datasets(status);
CREATE INDEX idx_datasets_owner_id ON modeling.datasets(owner_id);
CREATE INDEX idx_datasets_slug ON modeling.datasets(slug);

-- 字段定义表
CREATE TABLE IF NOT EXISTS modeling.fields (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    dataset_id UUID NOT NULL REFERENCES modeling.datasets(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL,
    description TEXT,
    data_type VARCHAR(50) NOT NULL CHECK (data_type IN (
        'string', 'number', 'boolean', 'date', 'datetime',
        'json', 'array', 'geo'
    )),
    is_dimension BOOLEAN DEFAULT TRUE,
    is_measure BOOLEAN DEFAULT FALSE,
    aggregation VARCHAR(20) CHECK (aggregation IN (
        NULL, 'sum', 'avg', 'count', 'min', 'max',
        'count_distinct', 'median', 'stddev', 'variance'
    )),
    source_field_name VARCHAR(255),
    source_field_type VARCHAR(50),
    format_mask VARCHAR(100),
    default_value TEXT,
    is_required BOOLEAN DEFAULT FALSE,
    is_unique BOOLEAN DEFAULT FALSE,
    is_sensitive BOOLEAN DEFAULT FALSE,
    sort_order INTEGER DEFAULT 0,
    status VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'inactive', 'hidden')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(dataset_id, slug)
);

CREATE INDEX idx_fields_dataset_id ON modeling.fields(dataset_id);
CREATE INDEX idx_fields_data_type ON modeling.fields(data_type);
CREATE INDEX idx_fields_is_dimension ON modeling.fields(is_dimension);
CREATE INDEX idx_fields_is_measure ON modeling.fields(is_measure);
CREATE INDEX idx_fields_slug ON modeling.fields(slug);

-- 关系定义表
CREATE TABLE IF NOT EXISTS modeling.relationships (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    dataset_id UUID NOT NULL REFERENCES modeling.datasets(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    from_field_id UUID REFERENCES modeling.fields(id) ON DELETE CASCADE,
    to_field_id UUID REFERENCES modeling.fields(id) ON DELETE CASCADE,
    relationship_type VARCHAR(20) NOT NULL CHECK (relationship_type IN (
        'one_to_one', 'one_to_many', 'many_to_one', 'many_to_many'
    )),
    join_type VARCHAR(20) DEFAULT 'left' CHECK (join_type IN ('left', 'right', 'inner', 'full')),
    condition JSONB,
    status VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'inactive')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(dataset_id, name)
);

CREATE INDEX idx_relationships_dataset_id ON modeling.relationships(dataset_id);
CREATE INDEX idx_relationships_from_field ON modeling.relationships(from_field_id);
CREATE INDEX idx_relationships_to_field ON modeling.relationships(to_field_id);

-- 指标定义表
CREATE TABLE IF NOT EXISTS modeling.metrics (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    dataset_id UUID NOT NULL REFERENCES modeling.datasets(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL,
    description TEXT,
    formula TEXT,
    field_ids JSONB DEFAULT '[]',
    display_format VARCHAR(20) DEFAULT 'number' CHECK (display_format IN ('number', 'percentage', 'currency', 'duration')),
    unit VARCHAR(50),
    sort_order INTEGER DEFAULT 0,
    status VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'inactive', 'hidden')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(dataset_id, slug)
);

CREATE INDEX idx_metrics_dataset_id ON modeling.metrics(dataset_id);
CREATE INDEX idx_metrics_slug ON modeling.metrics(slug);
