-- Migration: 008_create_visualization_tables
-- Description: 创建可视化服务相关表（看板、组件）

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- 创建 visualization schema
CREATE SCHEMA IF NOT EXISTS visualization;

-- 看板表
CREATE TABLE IF NOT EXISTS visualization.dashboards (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL,
    description TEXT,
    layout JSONB,
    settings JSONB DEFAULT '{}',
    dataset_ids JSONB DEFAULT '[]',
    status VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'inactive', 'archived')),
    owner_id UUID,
    is_public BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_by UUID,
    updated_by UUID,
    UNIQUE(tenant_id, slug)
);

CREATE INDEX idx_dashboards_tenant_id ON visualization.dashboards(tenant_id);
CREATE INDEX idx_dashboards_status ON visualization.dashboards(status);
CREATE INDEX idx_dashboards_owner_id ON visualization.dashboards(owner_id);
CREATE INDEX idx_dashboards_slug ON visualization.dashboards(slug);

-- 可视化组件表
CREATE TABLE IF NOT EXISTS visualization.components (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    dashboard_id UUID NOT NULL REFERENCES visualization.dashboards(id) ON DELETE CASCADE,
    type VARCHAR(50) NOT NULL CHECK (type IN (
        'line', 'bar', 'pie', 'area', 'scatter', 'table',
        'number', 'gauge', 'funnel', 'heatmap', 'map',
        'text', 'image', 'filter', 'date_range'
    )),
    config JSONB NOT NULL,
    position JSONB,
    size JSONB DEFAULT '{}',
    query_config JSONB,
    data_source_id UUID,
    title VARCHAR(255),
    description TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'inactive', 'hidden')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_by UUID,
    updated_by UUID
);

CREATE INDEX idx_components_dashboard_id ON visualization.components(dashboard_id);
CREATE INDEX idx_components_type ON visualization.components(type);
CREATE INDEX idx_components_status ON visualization.components(status);

-- 组件模板表
CREATE TABLE IF NOT EXISTS visualization.component_templates (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    component_type VARCHAR(50) NOT NULL CHECK (component_type IN (
        'line', 'bar', 'pie', 'area', 'scatter', 'table',
        'number', 'gauge', 'funnel', 'heatmap', 'map',
        'text', 'image', 'filter', 'date_range'
    )),
    template_config JSONB NOT NULL,
    thumbnail_url TEXT,
    category VARCHAR(100),
    is_public BOOLEAN DEFAULT FALSE,
    use_count INTEGER DEFAULT 0,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_by UUID
);

CREATE INDEX idx_component_templates_tenant_id ON visualization.component_templates(tenant_id);
CREATE INDEX idx_component_templates_type ON visualization.component_templates(component_type);
CREATE INDEX idx_component_templates_category ON visualization.component_templates(category);

COMMENT ON TABLE visualization.dashboards IS '看板定义表，存储所有仪表板的配置和布局';
COMMENT ON TABLE visualization.components IS '可视化组件表，存储看板中各个图表的配置';
COMMENT ON TABLE visualization.component_templates IS '组件模板表，提供可重用的可视化组件模板';
