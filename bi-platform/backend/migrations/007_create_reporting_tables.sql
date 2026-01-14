-- Migration: 007_create_reporting_tables
-- Description: 创建报告服务相关表

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- 创建 reporting schema
CREATE SCHEMA IF NOT EXISTS reporting;

-- 报告表
CREATE TABLE IF NOT EXISTS reporting.reports (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL,
    description TEXT,
    config JSONB NOT NULL,
    dataset_ids JSONB DEFAULT '[]',
    dashboard_ids JSONB DEFAULT '[]',
    status VARCHAR(20) NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published', 'archived')),
    owner_id UUID,
    is_public BOOLEAN DEFAULT FALSE,
    schedule_config JSONB,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_by UUID,
    updated_by UUID,
    UNIQUE(tenant_id, slug)
);

CREATE INDEX idx_reports_tenant_id ON reporting.reports(tenant_id);
CREATE INDEX idx_reports_status ON reporting.reports(status);
CREATE INDEX idx_reports_owner_id ON reporting.reports(owner_id);
CREATE INDEX idx_reports_slug ON reporting.reports(slug);

-- 报告版本表
CREATE TABLE IF NOT EXISTS reporting.report_versions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    report_id UUID NOT NULL REFERENCES reporting.reports(id) ON DELETE CASCADE,
    version INTEGER NOT NULL DEFAULT 1,
    config JSONB NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_by UUID,
    UNIQUE(report_id, version)
);

CREATE INDEX idx_report_versions_report_id ON reporting.report_versions(report_id);

-- 报告分享表
CREATE TABLE IF NOT EXISTS reporting.report_shares (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    report_id UUID NOT NULL REFERENCES reporting.reports(id) ON DELETE CASCADE,
    shared_by UUID,
    shared_with JSONB DEFAULT '[]',
    expires_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(report_id, shared_by)
);

CREATE INDEX idx_report_shares_report_id ON reporting.report_shares(report_id);
CREATE INDEX idx_report_shares_expires_at ON reporting.report_shares(expires_at);

COMMENT ON TABLE reporting.reports IS '报告定义表，存储所有报告的配置';
COMMENT ON TABLE reporting.report_versions IS '报告版本历史表，追踪报告的变更历史';
COMMENT ON TABLE reporting.report_shares IS '报告分享表，管理报告的分享权限和过期时间';
