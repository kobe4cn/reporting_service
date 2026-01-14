-- Migration: 012_create_collaboration_tables
-- Description: 创建协作服务相关表（实时协作、订阅）

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- 创建 collaboration schema
CREATE SCHEMA IF NOT EXISTS collaboration;

-- 协作会话表
CREATE TABLE IF NOT EXISTS collaboration.collaboration_sessions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    resource_type VARCHAR(50) NOT NULL CHECK (resource_type IN ('dashboard', 'report', 'dataset')),
    resource_id UUID NOT NULL,
    session_token VARCHAR(255) NOT NULL UNIQUE,
    participants JSONB DEFAULT '[]',
    active_participants INTEGER DEFAULT 0,
    status VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'idle', 'terminated')),
    started_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_activity_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at TIMESTAMP WITH TIME ZONE,
    created_by UUID
);

CREATE INDEX idx_collaboration_sessions_resource ON collaboration.collaboration_sessions(resource_type, resource_id);
CREATE INDEX idx_collaboration_sessions_tenant ON collaboration.collaboration_sessions(tenant_id);
CREATE INDEX idx_collaboration_sessions_status ON collaboration.collaboration_sessions(status);
CREATE INDEX idx_collaboration_sessions_expires ON collaboration.collaboration_sessions(expires_at);

-- 协作事件表（光标位置、选择等）
CREATE TABLE IF NOT EXISTS collaboration.collaboration_events (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    session_id UUID NOT NULL REFERENCES collaboration.collaboration_sessions(id) ON DELETE CASCADE,
    user_id UUID NOT NULL,
    event_type VARCHAR(50) NOT NULL CHECK (event_type IN ('cursor', 'selection', 'filter', 'edit', 'comment')),
    event_data JSONB DEFAULT '{}',
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_collaboration_events_session ON collaboration.collaboration_events(session_id);
CREATE INDEX idx_collaboration_events_user ON collaboration.collaboration_events(user_id);
CREATE INDEX idx_collaboration_events_type ON collaboration.collaboration_events(event_type);
CREATE INDEX idx_collaboration_events_created ON collaboration.collaboration_events(created_at DESC);

-- 订阅表
CREATE TABLE IF NOT EXISTS collaboration.subscriptions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    user_id UUID NOT NULL,
    resource_type VARCHAR(50) NOT NULL CHECK (resource_type IN ('dashboard', 'report', 'dataset', 'alert')),
    resource_id UUID,
    subscription_type VARCHAR(20) NOT NULL CHECK (subscription_type IN ('update', 'comment', 'alert')),
    notification_config JSONB NOT NULL DEFAULT '{}',
    is_active BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(tenant_id, user_id, resource_type, resource_id, subscription_type)
);

CREATE INDEX idx_subscriptions_tenant ON collaboration.subscriptions(tenant_id);
CREATE INDEX idx_subscriptions_user ON collaboration.subscriptions(user_id);
CREATE INDEX idx_subscriptions_resource ON collaboration.subscriptions(resource_type, resource_id);
CREATE INDEX idx_subscriptions_active ON collaboration.subscriptions(is_active);

-- 通知历史表
CREATE TABLE IF NOT EXISTS collaboration.notifications (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    user_id UUID NOT NULL,
    notification_type VARCHAR(50) NOT NULL CHECK (notification_type IN ('subscription', 'collaboration_invite', 'comment', 'alert')),
    title VARCHAR(255),
    message TEXT,
    metadata JSONB DEFAULT '{}',
    read_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at TIMESTAMP WITH TIME ZONE
);

CREATE INDEX idx_notifications_tenant ON collaboration.notifications(tenant_id);
CREATE INDEX idx_notifications_user ON collaboration.notifications(user_id);
CREATE INDEX idx_notifications_type ON collaboration.notifications(notification_type);
CREATE INDEX idx_notifications_read ON collaboration.notifications(read_at);
CREATE INDEX idx_notifications_created ON collaboration.notifications(created_at DESC);

COMMENT ON TABLE collaboration.collaboration_sessions IS '协作会话表，管理实时会话和参与者';
COMMENT ON TABLE collaboration.collaboration_events IS '协作事件表，记录实时协作中的操作（光标、选择等）';
COMMENT ON TABLE collaboration.subscriptions IS '订阅表，管理用户对资源变更的订阅';
COMMENT ON TABLE collaboration.notifications IS '通知历史表，存储所有发送给用户的通知';
