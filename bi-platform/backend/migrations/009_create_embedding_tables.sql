-- Migration: 009_create_embedding_tables
-- Description: 创建嵌入服务和语义搜索相关表
-- 
-- 重要提示: 此迁移需要 pgvector 扩展支持向量数据类型
-- 如果扩展未安装，迁移将失败。安装方法:
--   1. Ubuntu/Debian: apt-get install postgresql-16-pgvector (根据 PostgreSQL 版本调整)
--   2. macOS: brew install pgvector
--   3. Docker: 使用包含 pgvector 的镜像，如 pgvector/pgvector:pg16
--   4. 如果不需要嵌入功能，可以暂时跳过此迁移（注释掉下面的 CREATE EXTENSION）

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "vector";

-- 创建 embedding schema
CREATE SCHEMA IF NOT EXISTS embedding;

-- 文档嵌入表
CREATE TABLE IF NOT EXISTS embedding.document_embeddings (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    entity_type VARCHAR(50) NOT NULL CHECK (entity_type IN (
        'dataset', 'dashboard', 'report', 'chart', 'field', 'metric'
    )),
    entity_id UUID NOT NULL,
    content_text TEXT NOT NULL,
    content_hash VARCHAR(64) NOT NULL UNIQUE,
    embedding_vector vector(1536),
    metadata JSONB DEFAULT '{}',
    model_name VARCHAR(100) NOT NULL DEFAULT 'text-embedding-ada-002',
    chunk_index INTEGER DEFAULT 0,
    chunk_count INTEGER,
    language VARCHAR(10) DEFAULT 'zh',
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(entity_type, entity_id, content_hash)
);

CREATE INDEX idx_document_embeddings_tenant ON embedding.document_embeddings(tenant_id);
CREATE INDEX idx_document_embeddings_entity ON embedding.document_embeddings(entity_type, entity_id);
CREATE INDEX idx_document_embeddings_hash ON embedding.document_embeddings(content_hash);
-- ivfflat 索引需要数据才能创建，暂时注释掉，等有数据后再创建
-- 创建命令: CREATE INDEX idx_document_embeddings_vector ON embedding.document_embeddings USING ivfflat(embedding_vector vector_cosine_ops) WITH (lists = 100);

-- 语义搜索历史表
CREATE TABLE IF NOT EXISTS embedding.semantic_search_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    user_id UUID,
    query_text TEXT NOT NULL,
    query_vector vector(1536),
    results JSONB,
    result_count INTEGER,
    clicked_result_id UUID,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_semantic_search_history_tenant ON embedding.semantic_search_history(tenant_id);
CREATE INDEX idx_semantic_search_history_user ON embedding.semantic_search_history(user_id);
CREATE INDEX idx_semantic_search_history_created ON embedding.semantic_search_history(created_at DESC);
-- ivfflat 索引需要数据才能创建，暂时注释掉，等有数据后再创建
-- 创建命令: CREATE INDEX idx_semantic_search_history_vector ON embedding.semantic_search_history USING ivfflat(query_vector vector_cosine_ops) WITH (lists = 100);

COMMENT ON TABLE embedding.document_embeddings IS '文档嵌入表，存储文本的向量表示用于语义搜索';
COMMENT ON TABLE embedding.semantic_search_history IS '语义搜索历史表，记录用户的搜索行为用于优化';
