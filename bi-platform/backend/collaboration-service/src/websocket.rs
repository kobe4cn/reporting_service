//! WebSocket 实时推送模块
//!
//! 提供实时消息推送能力，支持通知、评论更新、告警触发等事件的即时推送

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

/// WebSocket 事件类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsEvent {
    /// 新通知
    Notification {
        id: String,
        title: String,
        message: String,
        notification_type: String,
    },
    /// 评论更新
    CommentUpdate {
        resource_id: String,
        resource_type: String,
        action: CommentAction,
        comment_id: String,
    },
    /// 告警触发
    AlertTriggered {
        alert_id: String,
        alert_name: String,
        condition_value: serde_json::Value,
    },
    /// 分享访问
    ShareAccessed {
        share_id: String,
        resource_id: String,
        accessor_id: Option<String>,
    },
    /// 工作空间成员变更
    WorkspaceMemberChange {
        workspace_id: String,
        user_id: String,
        action: MemberAction,
    },
    /// 权限变更
    PermissionChange {
        resource_id: String,
        resource_type: String,
        user_id: String,
        new_permission: String,
    },
    /// 资源更新
    ResourceUpdate {
        resource_id: String,
        resource_type: String,
        action: ResourceAction,
        updated_by: String,
    },
    /// 心跳响应
    Pong { timestamp: i64 },
    /// 连接确认
    Connected { user_id: String, session_id: String },
    /// 错误消息
    Error { code: String, message: String },
}

/// 评论操作类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommentAction {
    Created,
    Updated,
    Deleted,
    Resolved,
    ReactionAdded,
    ReactionRemoved,
}

/// 成员操作类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberAction {
    Joined,
    Left,
    RoleChanged,
}

/// 资源操作类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceAction {
    Created,
    Updated,
    Deleted,
    Shared,
    Unshared,
}

/// WebSocket 客户端消息
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsClientMessage {
    /// 心跳
    Ping { timestamp: i64 },
    /// 订阅资源
    Subscribe { resource_ids: Vec<String> },
    /// 取消订阅
    Unsubscribe { resource_ids: Vec<String> },
    /// 订阅工作空间
    SubscribeWorkspace { workspace_id: String },
    /// 取消订阅工作空间
    UnsubscribeWorkspace { workspace_id: String },
}

/// WebSocket 连接信息
#[derive(Debug, Clone)]
pub struct WsConnection {
    pub user_id: String,
    pub tenant_id: String,
    pub session_id: String,
    pub subscribed_resources: Vec<String>,
    pub subscribed_workspaces: Vec<String>,
}

/// WebSocket 连接管理器
pub struct WsConnectionManager {
    /// 用户连接映射 (user_id -> 多个连接的发送通道)
    connections: RwLock<HashMap<String, Vec<(String, broadcast::Sender<WsEvent>)>>>,
    /// 资源订阅映射 (resource_id -> 订阅的用户ID列表)
    resource_subscriptions: RwLock<HashMap<String, Vec<String>>>,
    /// 工作空间订阅映射 (workspace_id -> 订阅的用户ID列表)
    workspace_subscriptions: RwLock<HashMap<String, Vec<String>>>,
}

impl WsConnectionManager {
    pub fn new() -> Self {
        Self {
            connections: RwLock::new(HashMap::new()),
            resource_subscriptions: RwLock::new(HashMap::new()),
            workspace_subscriptions: RwLock::new(HashMap::new()),
        }
    }

    /// 注册新连接
    pub async fn register(
        &self,
        user_id: &str,
        session_id: &str,
    ) -> broadcast::Receiver<WsEvent> {
        let (tx, rx) = broadcast::channel(100);
        let mut connections = self.connections.write().await;
        connections
            .entry(user_id.to_string())
            .or_default()
            .push((session_id.to_string(), tx));
        rx
    }

    /// 移除连接
    pub async fn unregister(&self, user_id: &str, session_id: &str) {
        let mut connections = self.connections.write().await;
        if let Some(user_connections) = connections.get_mut(user_id) {
            user_connections.retain(|(sid, _)| sid != session_id);
            if user_connections.is_empty() {
                connections.remove(user_id);
            }
        }

        // 同时清理订阅
        let mut resource_subs = self.resource_subscriptions.write().await;
        for subscribers in resource_subs.values_mut() {
            subscribers.retain(|uid| uid != user_id);
        }

        let mut workspace_subs = self.workspace_subscriptions.write().await;
        for subscribers in workspace_subs.values_mut() {
            subscribers.retain(|uid| uid != user_id);
        }
    }

    /// 订阅资源
    pub async fn subscribe_resource(&self, user_id: &str, resource_id: &str) {
        let mut subs = self.resource_subscriptions.write().await;
        subs.entry(resource_id.to_string())
            .or_default()
            .push(user_id.to_string());
    }

    /// 取消订阅资源
    pub async fn unsubscribe_resource(&self, user_id: &str, resource_id: &str) {
        let mut subs = self.resource_subscriptions.write().await;
        if let Some(subscribers) = subs.get_mut(resource_id) {
            subscribers.retain(|uid| uid != user_id);
        }
    }

    /// 订阅工作空间
    pub async fn subscribe_workspace(&self, user_id: &str, workspace_id: &str) {
        let mut subs = self.workspace_subscriptions.write().await;
        subs.entry(workspace_id.to_string())
            .or_default()
            .push(user_id.to_string());
    }

    /// 取消订阅工作空间
    pub async fn unsubscribe_workspace(&self, user_id: &str, workspace_id: &str) {
        let mut subs = self.workspace_subscriptions.write().await;
        if let Some(subscribers) = subs.get_mut(workspace_id) {
            subscribers.retain(|uid| uid != user_id);
        }
    }

    /// 向用户发送事件
    pub async fn send_to_user(&self, user_id: &str, event: WsEvent) {
        let connections = self.connections.read().await;
        if let Some(user_connections) = connections.get(user_id) {
            for (_, tx) in user_connections {
                let _ = tx.send(event.clone());
            }
        }
    }

    /// 向多个用户发送事件
    pub async fn send_to_users(&self, user_ids: &[String], event: WsEvent) {
        let connections = self.connections.read().await;
        for user_id in user_ids {
            if let Some(user_connections) = connections.get(user_id) {
                for (_, tx) in user_connections {
                    let _ = tx.send(event.clone());
                }
            }
        }
    }

    /// 向资源订阅者发送事件
    pub async fn send_to_resource_subscribers(&self, resource_id: &str, event: WsEvent) {
        let subs = self.resource_subscriptions.read().await;
        if let Some(subscribers) = subs.get(resource_id) {
            self.send_to_users(subscribers, event).await;
        }
    }

    /// 向工作空间订阅者发送事件
    pub async fn send_to_workspace_subscribers(&self, workspace_id: &str, event: WsEvent) {
        let subs = self.workspace_subscriptions.read().await;
        if let Some(subscribers) = subs.get(workspace_id) {
            self.send_to_users(subscribers, event).await;
        }
    }

    /// 广播事件给所有连接
    pub async fn broadcast(&self, event: WsEvent) {
        let connections = self.connections.read().await;
        for user_connections in connections.values() {
            for (_, tx) in user_connections {
                let _ = tx.send(event.clone());
            }
        }
    }

    /// 获取在线用户数
    pub async fn online_user_count(&self) -> usize {
        self.connections.read().await.len()
    }

    /// 获取总连接数
    pub async fn total_connection_count(&self) -> usize {
        self.connections
            .read()
            .await
            .values()
            .map(|v| v.len())
            .sum()
    }

    /// 检查用户是否在线
    pub async fn is_user_online(&self, user_id: &str) -> bool {
        self.connections.read().await.contains_key(user_id)
    }
}

impl Default for WsConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}

/// WebSocket 状态
pub struct WsState {
    pub connection_manager: Arc<WsConnectionManager>,
}

/// WebSocket 连接查询参数
#[derive(Debug, Deserialize)]
pub struct WsConnectQuery {
    pub user_id: String,
    pub tenant_id: String,
    pub token: Option<String>,
}

/// WebSocket 升级处理器
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(query): Query<WsConnectQuery>,
    State(state): State<Arc<WsState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, query, state))
}

/// 处理 WebSocket 连接
async fn handle_socket(socket: WebSocket, query: WsConnectQuery, state: Arc<WsState>) {
    let session_id = uuid::Uuid::new_v4().to_string();
    let user_id = query.user_id.clone();

    // 注册连接
    let mut rx = state
        .connection_manager
        .register(&user_id, &session_id)
        .await;

    let (mut sender, mut receiver) = socket.split();

    // 发送连接确认
    let connected_event = WsEvent::Connected {
        user_id: user_id.clone(),
        session_id: session_id.clone(),
    };
    if let Ok(json) = serde_json::to_string(&connected_event) {
        let _ = sender.send(Message::Text(json.into())).await;
    }

    let user_id_clone = user_id.clone();
    let state_clone = Arc::clone(&state);

    // 接收来自广播的消息并发送给客户端
    let send_task = tokio::spawn(async move {
        while let Ok(event) = rx.recv().await {
            if let Ok(json) = serde_json::to_string(&event) {
                if sender.send(Message::Text(json.into())).await.is_err() {
                    break;
                }
            }
        }
    });

    // 处理来自客户端的消息
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(text) => {
                    if let Ok(client_msg) = serde_json::from_str::<WsClientMessage>(&text) {
                        handle_client_message(
                            &state_clone,
                            &user_id_clone,
                            client_msg,
                        )
                        .await;
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    });

    // 等待任意任务完成
    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }

    // 清理连接
    state.connection_manager.unregister(&user_id, &session_id).await;
}

/// 处理客户端消息
async fn handle_client_message(
    state: &Arc<WsState>,
    user_id: &str,
    message: WsClientMessage,
) {
    match message {
        WsClientMessage::Ping { timestamp } => {
            let pong = WsEvent::Pong { timestamp };
            state.connection_manager.send_to_user(user_id, pong).await;
        }
        WsClientMessage::Subscribe { resource_ids } => {
            for resource_id in resource_ids {
                state
                    .connection_manager
                    .subscribe_resource(user_id, &resource_id)
                    .await;
            }
        }
        WsClientMessage::Unsubscribe { resource_ids } => {
            for resource_id in resource_ids {
                state
                    .connection_manager
                    .unsubscribe_resource(user_id, &resource_id)
                    .await;
            }
        }
        WsClientMessage::SubscribeWorkspace { workspace_id } => {
            state
                .connection_manager
                .subscribe_workspace(user_id, &workspace_id)
                .await;
        }
        WsClientMessage::UnsubscribeWorkspace { workspace_id } => {
            state
                .connection_manager
                .unsubscribe_workspace(user_id, &workspace_id)
                .await;
        }
    }
}

/// 事件发布者辅助结构
///
/// 用于从服务层方便地发布事件到 WebSocket
pub struct EventPublisher {
    connection_manager: Arc<WsConnectionManager>,
}

impl EventPublisher {
    pub fn new(connection_manager: Arc<WsConnectionManager>) -> Self {
        Self { connection_manager }
    }

    /// 发送通知事件
    pub async fn publish_notification(
        &self,
        user_id: &str,
        notification_id: &str,
        title: &str,
        message: &str,
        notification_type: &str,
    ) {
        let event = WsEvent::Notification {
            id: notification_id.to_string(),
            title: title.to_string(),
            message: message.to_string(),
            notification_type: notification_type.to_string(),
        };
        self.connection_manager.send_to_user(user_id, event).await;
    }

    /// 发送评论更新事件
    pub async fn publish_comment_update(
        &self,
        resource_id: &str,
        resource_type: &str,
        action: CommentAction,
        comment_id: &str,
    ) {
        let event = WsEvent::CommentUpdate {
            resource_id: resource_id.to_string(),
            resource_type: resource_type.to_string(),
            action,
            comment_id: comment_id.to_string(),
        };
        self.connection_manager
            .send_to_resource_subscribers(resource_id, event)
            .await;
    }

    /// 发送告警触发事件
    pub async fn publish_alert_triggered(
        &self,
        user_ids: &[String],
        alert_id: &str,
        alert_name: &str,
        condition_value: serde_json::Value,
    ) {
        let event = WsEvent::AlertTriggered {
            alert_id: alert_id.to_string(),
            alert_name: alert_name.to_string(),
            condition_value,
        };
        self.connection_manager.send_to_users(user_ids, event).await;
    }

    /// 发送分享访问事件
    pub async fn publish_share_accessed(
        &self,
        owner_id: &str,
        share_id: &str,
        resource_id: &str,
        accessor_id: Option<&str>,
    ) {
        let event = WsEvent::ShareAccessed {
            share_id: share_id.to_string(),
            resource_id: resource_id.to_string(),
            accessor_id: accessor_id.map(String::from),
        };
        self.connection_manager.send_to_user(owner_id, event).await;
    }

    /// 发送工作空间成员变更事件
    pub async fn publish_workspace_member_change(
        &self,
        workspace_id: &str,
        user_id: &str,
        action: MemberAction,
    ) {
        let event = WsEvent::WorkspaceMemberChange {
            workspace_id: workspace_id.to_string(),
            user_id: user_id.to_string(),
            action,
        };
        self.connection_manager
            .send_to_workspace_subscribers(workspace_id, event)
            .await;
    }

    /// 发送权限变更事件
    pub async fn publish_permission_change(
        &self,
        user_id: &str,
        resource_id: &str,
        resource_type: &str,
        new_permission: &str,
    ) {
        let event = WsEvent::PermissionChange {
            resource_id: resource_id.to_string(),
            resource_type: resource_type.to_string(),
            user_id: user_id.to_string(),
            new_permission: new_permission.to_string(),
        };
        self.connection_manager.send_to_user(user_id, event).await;
    }

    /// 发送资源更新事件
    pub async fn publish_resource_update(
        &self,
        resource_id: &str,
        resource_type: &str,
        action: ResourceAction,
        updated_by: &str,
    ) {
        let event = WsEvent::ResourceUpdate {
            resource_id: resource_id.to_string(),
            resource_type: resource_type.to_string(),
            action,
            updated_by: updated_by.to_string(),
        };
        self.connection_manager
            .send_to_resource_subscribers(resource_id, event)
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_connection_manager() {
        let manager = WsConnectionManager::new();

        // 注册连接
        let _rx = manager.register("user-1", "session-1").await;
        assert!(manager.is_user_online("user-1").await);
        assert_eq!(manager.online_user_count().await, 1);

        // 订阅资源
        manager.subscribe_resource("user-1", "resource-1").await;

        // 注销连接
        manager.unregister("user-1", "session-1").await;
        assert!(!manager.is_user_online("user-1").await);
        assert_eq!(manager.online_user_count().await, 0);
    }

    #[tokio::test]
    async fn test_multiple_connections_per_user() {
        let manager = WsConnectionManager::new();

        let _rx1 = manager.register("user-1", "session-1").await;
        let _rx2 = manager.register("user-1", "session-2").await;

        assert_eq!(manager.online_user_count().await, 1);
        assert_eq!(manager.total_connection_count().await, 2);

        manager.unregister("user-1", "session-1").await;
        assert!(manager.is_user_online("user-1").await);
        assert_eq!(manager.total_connection_count().await, 1);

        manager.unregister("user-1", "session-2").await;
        assert!(!manager.is_user_online("user-1").await);
    }
}
