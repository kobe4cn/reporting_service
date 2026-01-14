-- Migration: 010_create_quality_tables
-- Description: 创建数据质量服务相关表

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- 创建 quality schema
CREATE SCHEMA IF NOT EXISTS quality;

-- 质量规则表
CREATE TABLE IF NOT EXISTS quality.quality_rules (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    dataset_id UUID REFERENCES modeling.datasets(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    rule_type VARCHAR(50) NOT NULL CHECK (rule_type IN (
        'completeness', 'accuracy', 'consistency',
        'uniqueness', 'validity', 'timeliness',
        'custom'
    )),
    rule_config JSONB NOT NULL,
    severity VARCHAR(20) NOT NULL DEFAULT 'warning' CHECK (severity IN ('error', 'warning', 'info')),
    is_active BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_by UUID,
    updated_by UUID
);

CREATE INDEX idx_quality_rules_tenant ON quality.quality_rules(tenant_id);
CREATE INDEX idx_quality_rules_dataset ON quality.quality_rules(dataset_id);
CREATE INDEX idx_quality_rules_type ON quality.quality_rules(rule_type);
CREATE INDEX idx_quality_rules_active ON quality.quality_rules(is_active);

-- 质量检查执行历史表
CREATE TABLE IF NOT EXISTS quality.quality_checks (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    rule_id UUID NOT NULL REFERENCES quality.quality_rules(id) ON DELETE CASCADE,
    dataset_id UUID NOT NULL REFERENCES modeling.datasets(id) ON DELETE CASCADE,
    status VARCHAR(20) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'running', 'completed', 'failed')),
    result_summary JSONB,
    total_rows_checked INTEGER,
    passed_rows INTEGER,
    failed_rows INTEGER,
    warning_count INTEGER,
    error_count INTEGER,
    issues_found JSONB DEFAULT '[]',
    started_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    completed_at TIMESTAMP WITH TIME ZONE,
    execution_time_ms INTEGER,
    created_by UUID
);

CREATE INDEX idx_quality_checks_rule ON quality.quality_checks(rule_id);
CREATE INDEX idx_quality_checks_dataset ON quality.quality_checks(dataset_id);
CREATE INDEX idx_quality_checks_status ON quality.quality_checks(status);
CREATE INDEX idx_quality_checks_started ON quality.quality_checks(started_at DESC);

-- 质量异常表
CREATE TABLE IF NOT EXISTS quality.quality_anomalies (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    dataset_id UUID NOT NULL REFERENCES modeling.datasets(id) ON DELETE CASCADE,
    check_id UUID REFERENCES quality.quality_checks(id) ON DELETE CASCADE,
    field_id UUID REFERENCES modeling.fields(id),
    anomaly_type VARCHAR(50) NOT NULL CHECK (anomaly_type IN (
        'null_value', 'duplicate', 'outlier', 'invalid_format',
        'referential_integrity', 'inconsistent_value', 'custom'
    )),
    severity VARCHAR(20) NOT NULL DEFAULT 'warning' CHECK (severity IN ('error', 'warning', 'info')),
    description TEXT,
    sample_data JSONB,
    affected_rows INTEGER DEFAULT 0,
    detected_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    resolved_at TIMESTAMP WITH TIME ZONE,
    resolved_by UUID
);

CREATE INDEX idx_anomalies_dataset ON quality.quality_anomalies(dataset_id);
CREATE INDEX idx_anomalies_check ON quality.quality_anomalies(check_id);
CREATE INDEX idx_anomalies_field ON quality.quality_anomalies(field_id);
CREATE INDEX idx_anomalies_resolved ON quality.quality_anomalies(resolved_at DESC);

COMMENT ON TABLE quality.quality_rules IS '质量规则定义表，存储数据质量检查的规则和配置';
COMMENT ON TABLE quality.quality_checks IS '质量检查执行历史表，记录每次质量检查的执行结果';
COMMENT ON TABLE quality.quality_anomalies IS '质量异常表，记录检测到的数据异常和问题';
