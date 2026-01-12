-- Migration: 004_create_query_history
-- Description: 创建查询历史、缓存和状态表

-- 启用必要的扩展
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- 查询历史表
CREATE TABLE IF NOT EXISTS query_engine.query_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    user_id UUID,
    query_id VARCHAR(255) NOT NULL UNIQUE,
    query_type VARCHAR(50) NOT NULL DEFAULT 'nlq',
    request JSONB NOT NULL,
    sql_generated TEXT,
    execution_plan JSONB,
    status VARCHAR(20) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'running', 'completed', 'failed', 'cancelled')),
    error_message TEXT,
    row_count INTEGER,
    execution_time_ms INTEGER,
    result_size_bytes BIGINT,
    from_cache BOOLEAN DEFAULT FALSE,
    dataset_id UUID,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    started_at TIMESTAMP WITH TIME ZONE,
    completed_at TIMESTAMP WITH TIME ZONE,
);

CREATE INDEX idx_query_history_tenant_id ON query_engine.query_history(tenant_id);
CREATE INDEX idx_query_history_user_id ON query_engine.query_history(user_id);
CREATE INDEX idx_query_history_query_id ON query_engine.query_history(query_id);
CREATE INDEX idx_query_history_status ON query_engine.query_history(status);
CREATE INDEX idx_query_history_dataset_id ON query_engine.query_history(dataset_id);
CREATE INDEX idx_query_history_created_at ON query_engine.query_history(created_at DESC);

-- 查询缓存表
CREATE TABLE IF NOT EXISTS query_engine.query_cache (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    cache_key VARCHAR(512) NOT NULL UNIQUE,
    query_json JSONB NOT NULL,
    sql TEXT NOT NULL,
    result JSONB,
    row_count INTEGER,
    execution_time_ms INTEGER,
    result_size_bytes BIGINT,
    dataset_id UUID,
    hit_count INTEGER DEFAULT 1,
    last_accessed_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
);

CREATE INDEX idx_query_cache_cache_key ON query_engine.query_cache(cache_key);
CREATE INDEX idx_query_cache_dataset_id ON query_engine.query_cache(dataset_id);
CREATE INDEX idx_query_cache_expires_at ON query_engine.query_cache(expires_at);

-- 查询状态表（实时追踪执行中查询）
CREATE TABLE IF NOT EXISTS query_engine.query_state (
    query_id VARCHAR(255) PRIMARY KEY,
    status VARCHAR(20) NOT NULL CHECK (status IN ('pending', 'running', 'completed', 'failed', 'cancelled')),
    progress INTEGER DEFAULT 0 CHECK (progress >= 0 AND progress <= 100),
    estimated_rows INTEGER,
    rows_processed INTEGER,
    started_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    error TEXT,
);

-- 缓存统计视图
CREATE OR REPLACE VIEW query_engine.cache_stats AS
SELECT
    COUNT(*) AS total_entries,
    SUM(pg_column_size(result, 'compressed')) AS total_size_bytes,
    SUM(hit_count) AS total_hits,
    SUM(row_count) - SUM(hit_count) AS total_misses,
    COALESCE(SUM(hit_count)::FLOAT / NULLIF(SUM(hit_count) + SUM(row_count) - SUM(hit_count), 0), 0) AS hit_rate,
    MIN(last_accessed_at) AS oldest_entry,
    MAX(last_accessed_at) AS newest_entry
FROM query_engine.query_cache
WHERE expires_at > CURRENT_TIMESTAMP;

COMMENT ON TABLE query_engine.query_history IS '查询历史记录，存储所有执行的查询';
COMMENT ON TABLE query_engine.query_cache IS '查询结果缓存，用于加速重复查询';
COMMENT ON TABLE query_engine.query_state IS '查询执行状态，追踪实时查询进度';
COMMENT ON COLUMN query_engine.query_history.query_type IS '查询类型：nlq(自然语言)、direct(SQL)';
COMMENT ON COLUMN query_engine.query_history.request IS '查询请求的完整 JSON';
COMMENT ON COLUMN query_engine.query_history.from_cache IS '结果是否来自缓存';
