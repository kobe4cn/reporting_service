-- Migration: 014_add_dataset_publish
-- Description: 添加数据集发布功能相关字段和版本管理表

-- 添加发布相关字段到 datasets 表
ALTER TABLE modeling.datasets
ADD COLUMN IF NOT EXISTS is_published BOOLEAN DEFAULT FALSE,
ADD COLUMN IF NOT EXISTS published_at TIMESTAMP WITH TIME ZONE,
ADD COLUMN IF NOT EXISTS published_by UUID,
ADD COLUMN IF NOT EXISTS current_version INTEGER DEFAULT 1;

CREATE INDEX IF NOT EXISTS idx_datasets_is_published ON modeling.datasets(is_published);

-- 创建数据集版本表，用于存储发布时的配置快照
CREATE TABLE IF NOT EXISTS modeling.dataset_versions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    dataset_id UUID NOT NULL REFERENCES modeling.datasets(id) ON DELETE CASCADE,
    version INTEGER NOT NULL,
    -- 发布时的完整配置快照
    schema_snapshot JSONB NOT NULL,
    -- 变更摘要
    change_summary TEXT,
    -- 发布者
    created_by UUID,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    -- 每个数据集的版本号唯一
    UNIQUE(dataset_id, version)
);

CREATE INDEX IF NOT EXISTS idx_dataset_versions_dataset_id ON modeling.dataset_versions(dataset_id);
CREATE INDEX IF NOT EXISTS idx_dataset_versions_created_at ON modeling.dataset_versions(created_at DESC);

-- 添加注释
COMMENT ON COLUMN modeling.datasets.is_published IS '是否已发布';
COMMENT ON COLUMN modeling.datasets.published_at IS '最近发布时间';
COMMENT ON COLUMN modeling.datasets.published_by IS '最近发布者 ID';
COMMENT ON COLUMN modeling.datasets.current_version IS '当前版本号';

COMMENT ON TABLE modeling.dataset_versions IS '数据集版本历史表';
COMMENT ON COLUMN modeling.dataset_versions.schema_snapshot IS '发布时的完整配置快照，包含 tables、relationships、calculatedFields 等';
COMMENT ON COLUMN modeling.dataset_versions.change_summary IS '版本变更摘要';
