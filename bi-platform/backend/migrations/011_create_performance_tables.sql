-- Migration: 011_create_performance_tables
-- Description: 创建性能监控和优化服务相关表

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- 创建 performance schema
CREATE SCHEMA IF NOT EXISTS performance;

-- 查询性能指标表
CREATE TABLE IF NOT EXISTS performance.query_metrics (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    query_id VARCHAR(255),
    query_type VARCHAR(50) NOT NULL CHECK (query_type IN ('nlq', 'direct', 'cached')),
    dataset_id UUID REFERENCES modeling.datasets(id) ON DELETE SET NULL,
    execution_time_ms INTEGER NOT NULL,
    rows_returned INTEGER,
    rows_limited BOOLEAN DEFAULT FALSE,
    result_size_bytes BIGINT,
    cache_hit BOOLEAN DEFAULT FALSE,
    status VARCHAR(20) NOT NULL CHECK (status IN ('success', 'error', 'timeout', 'cancelled')),
    error_message TEXT,
    cpu_time_ms INTEGER,
    io_time_ms INTEGER,
    memory_used_mb FLOAT,
    database_calls INTEGER DEFAULT 0,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_query_metrics_tenant ON performance.query_metrics(tenant_id);
CREATE INDEX idx_query_metrics_dataset ON performance.query_metrics(dataset_id);
CREATE INDEX idx_query_metrics_query_id ON performance.query_metrics(query_id);
CREATE INDEX idx_query_metrics_type ON performance.query_metrics(query_type);
CREATE INDEX idx_query_metrics_status ON performance.query_metrics(status);
CREATE INDEX idx_query_metrics_created ON performance.query_metrics(created_at DESC);

-- 数据源性能表
CREATE TABLE IF NOT EXISTS performance.datasource_metrics (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    datasource_id VARCHAR(255) REFERENCES datasources(id) ON DELETE CASCADE,
    operation_type VARCHAR(50) NOT NULL CHECK (operation_type IN ('connect', 'disconnect', 'query', 'health_check')),
    status VARCHAR(20) NOT NULL CHECK (status IN ('success', 'error', 'timeout')),
    latency_ms INTEGER,
    rows_affected INTEGER,
    error_message TEXT,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_datasource_metrics_tenant ON performance.datasource_metrics(tenant_id);
CREATE INDEX idx_datasource_metrics_datasource ON performance.datasource_metrics(datasource_id);
CREATE INDEX idx_datasource_metrics_operation ON performance.datasource_metrics(operation_type);
CREATE INDEX idx_datasource_metrics_created ON performance.datasource_metrics(created_at DESC);

-- 系统资源使用表
CREATE TABLE IF NOT EXISTS performance.system_metrics (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    metric_type VARCHAR(50) NOT NULL CHECK (metric_type IN (
        'cpu_usage', 'memory_usage', 'disk_usage', 'network_io',
        'active_connections', 'queue_length', 'cache_hit_rate', 'error_rate'
    )),
    metric_value JSONB NOT NULL,
    timestamp TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_system_metrics_type ON performance.system_metrics(metric_type);
CREATE INDEX idx_system_metrics_timestamp ON performance.system_metrics(timestamp DESC);

-- 慢查询检测表
CREATE TABLE IF NOT EXISTS performance.slow_queries (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    query_id VARCHAR(255),
    dataset_id UUID REFERENCES modeling.datasets(id) ON DELETE SET NULL,
    execution_time_ms INTEGER NOT NULL,
    rows_returned INTEGER,
    suggested_optimization TEXT,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    resolved_at TIMESTAMP WITH TIME ZONE,
    resolved BOOLEAN DEFAULT FALSE
);

CREATE INDEX idx_slow_queries_tenant ON performance.slow_queries(tenant_id);
CREATE INDEX idx_slow_queries_dataset ON performance.slow_queries(dataset_id);
CREATE INDEX idx_slow_queries_created ON performance.slow_queries(created_at DESC);
CREATE INDEX idx_slow_queries_resolved ON performance.slow_queries(resolved_at DESC);

COMMENT ON TABLE performance.query_metrics IS '查询性能指标表，记录每个查询的执行时间和资源使用';
COMMENT ON TABLE performance.datasource_metrics IS '数据源性能表，监控数据源连接健康状态';
COMMENT ON TABLE performance.system_metrics IS '系统资源使用表，存储系统级别的性能指标';
COMMENT ON TABLE performance.slow_queries IS '慢查询检测表，记录执行时间超过阈值的查询';
