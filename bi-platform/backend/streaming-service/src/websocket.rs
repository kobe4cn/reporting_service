//! WebSocket 实时推送服务
//!
//! 提供完整的 WebSocket 推送能力：
//! - 多客户端连接管理
//! - 订阅/取消订阅
//! - 广播和定向推送
//! - 心跳检测
//! - 连接恢复

use crate::models::StreamEvent;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    response::IntoResponse,
    routing::get,
    Router,
};
use dashmap::DashMap;
use futures::{
    stream::{SplitSink, SplitStream},
    SinkExt, StreamExt,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;
use tokio::sync::{mpsc, RwLock};
use tokio::time::interval;
use tracing::{debug, error, info, warn};

/// WebSocket 错误
#[derive(Debug, Error)]
pub enum WebSocketError {
    #[error("连接失败: {0}")]
    ConnectionFailed(String),

    #[error("发送失败: {0}")]
    SendFailed(String),

    #[error("连接已关闭")]
    ConnectionClosed,

    #[error("客户端未找到: {0}")]
    ClientNotFound(String),

    #[error("频道未找到: {0}")]
    ChannelNotFound(String),

    #[error("序列化错误: {0}")]
    SerializationError(String),

    #[error("认证失败")]
    AuthenticationFailed,
}

/// WebSocket 消息类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsMessage {
    /// 订阅频道
    Subscribe {
        channels: Vec<String>,
    },
    /// 取消订阅
    Unsubscribe {
        channels: Vec<String>,
    },
    /// 数据推送
    Data {
        channel: String,
        payload: serde_json::Value,
    },
    /// 心跳
    Ping {
        timestamp: i64,
    },
    /// 心跳响应
    Pong {
        timestamp: i64,
    },
    /// 确认
    Ack {
        message_id: String,
    },
    /// 错误
    Error {
        code: String,
        message: String,
    },
    /// 连接成功
    Connected {
        client_id: String,
    },
    /// 连接断开
    Disconnected {
        reason: String,
    },
}

/// 客户端连接配置
#[derive(Debug, Clone)]
pub struct ClientConfig {
    /// 心跳间隔（毫秒）
    pub heartbeat_interval_ms: u64,
    /// 心跳超时（毫秒）
    pub heartbeat_timeout_ms: u64,
    /// 最大消息大小
    pub max_message_size: usize,
    /// 发送缓冲区大小
    pub send_buffer_size: usize,
    /// 是否需要认证
    pub require_auth: bool,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            heartbeat_interval_ms: 30000,
            heartbeat_timeout_ms: 60000,
            max_message_size: 1024 * 1024, // 1MB
            send_buffer_size: 100,
            require_auth: false,
        }
    }
}

/// 客户端连接
pub struct ClientConnection {
    /// 客户端 ID
    pub id: String,
    /// 租户 ID
    pub tenant_id: Option<String>,
    /// 用户 ID
    pub user_id: Option<String>,
    /// 订阅的频道
    pub subscriptions: RwLock<HashSet<String>>,
    /// 发送通道
    sender: mpsc::Sender<WsMessage>,
    /// 是否已认证
    authenticated: AtomicBool,
    /// 连接时间
    connected_at: chrono::DateTime<chrono::Utc>,
    /// 最后活跃时间
    last_active: RwLock<chrono::DateTime<chrono::Utc>>,
    /// 发送的消息数
    messages_sent: AtomicU64,
    /// 接收的消息数
    messages_received: AtomicU64,
    /// 是否存活
    alive: AtomicBool,
}

impl ClientConnection {
    pub fn new(id: String, sender: mpsc::Sender<WsMessage>) -> Self {
        let now = chrono::Utc::now();
        Self {
            id,
            tenant_id: None,
            user_id: None,
            subscriptions: RwLock::new(HashSet::new()),
            sender,
            authenticated: AtomicBool::new(false),
            connected_at: now,
            last_active: RwLock::new(now),
            messages_sent: AtomicU64::new(0),
            messages_received: AtomicU64::new(0),
            alive: AtomicBool::new(true),
        }
    }

    /// 发送消息
    pub async fn send(&self, message: WsMessage) -> Result<(), WebSocketError> {
        if !self.alive.load(Ordering::Relaxed) {
            return Err(WebSocketError::ConnectionClosed);
        }

        self.sender
            .send(message)
            .await
            .map_err(|e| WebSocketError::SendFailed(e.to_string()))?;

        self.messages_sent.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// 订阅频道
    pub async fn subscribe(&self, channel: &str) {
        let mut subs = self.subscriptions.write().await;
        subs.insert(channel.to_string());
        debug!(client_id = %self.id, channel = %channel, "客户端订阅频道");
    }

    /// 取消订阅
    pub async fn unsubscribe(&self, channel: &str) {
        let mut subs = self.subscriptions.write().await;
        subs.remove(channel);
        debug!(client_id = %self.id, channel = %channel, "客户端取消订阅");
    }

    /// 检查是否订阅了某个频道
    pub async fn is_subscribed(&self, channel: &str) -> bool {
        let subs = self.subscriptions.read().await;
        subs.contains(channel)
    }

    /// 更新最后活跃时间
    pub async fn touch(&self) {
        let mut last = self.last_active.write().await;
        *last = chrono::Utc::now();
    }

    /// 标记为不活跃
    pub fn mark_dead(&self) {
        self.alive.store(false, Ordering::SeqCst);
    }

    /// 检查是否存活
    pub fn is_alive(&self) -> bool {
        self.alive.load(Ordering::Relaxed)
    }

    /// 获取连接统计
    pub async fn get_stats(&self) -> ClientStats {
        let subs = self.subscriptions.read().await;
        let last_active = *self.last_active.read().await;

        ClientStats {
            client_id: self.id.clone(),
            tenant_id: self.tenant_id.clone(),
            user_id: self.user_id.clone(),
            subscription_count: subs.len(),
            messages_sent: self.messages_sent.load(Ordering::Relaxed),
            messages_received: self.messages_received.load(Ordering::Relaxed),
            connected_at: self.connected_at,
            last_active,
            authenticated: self.authenticated.load(Ordering::Relaxed),
        }
    }
}

/// 客户端统计信息
#[derive(Debug, Clone, Serialize)]
pub struct ClientStats {
    pub client_id: String,
    pub tenant_id: Option<String>,
    pub user_id: Option<String>,
    pub subscription_count: usize,
    pub messages_sent: u64,
    pub messages_received: u64,
    pub connected_at: chrono::DateTime<chrono::Utc>,
    pub last_active: chrono::DateTime<chrono::Utc>,
    pub authenticated: bool,
}

/// WebSocket 服务
pub struct WebSocketService {
    /// 客户端连接
    clients: DashMap<String, Arc<ClientConnection>>,
    /// 频道订阅者
    channels: DashMap<String, HashSet<String>>,
    /// 配置
    config: ClientConfig,
    /// 流事件接收通道
    event_receiver: RwLock<Option<mpsc::Receiver<(String, StreamEvent)>>>,
    /// 事件发送通道
    event_sender: mpsc::Sender<(String, StreamEvent)>,
    /// 是否运行中
    running: AtomicBool,
}

impl WebSocketService {
    pub fn new(config: ClientConfig) -> Self {
        let (tx, rx) = mpsc::channel(10000);

        Self {
            clients: DashMap::new(),
            channels: DashMap::new(),
            config,
            event_receiver: RwLock::new(Some(rx)),
            event_sender: tx,
            running: AtomicBool::new(false),
        }
    }

    /// 启动服务
    pub async fn start(self: Arc<Self>) {
        if self.running.swap(true, Ordering::SeqCst) {
            return; // 已经在运行
        }

        info!("WebSocket 服务启动");

        // 启动事件分发任务
        let service = Arc::clone(&self);
        tokio::spawn(async move {
            service.run_event_dispatcher().await;
        });

        // 启动心跳检测任务
        let service = Arc::clone(&self);
        tokio::spawn(async move {
            service.run_heartbeat_checker().await;
        });
    }

    /// 停止服务
    pub async fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);

        // 关闭所有连接
        for entry in self.clients.iter() {
            entry.value().mark_dead();
            let _ = entry.value().send(WsMessage::Disconnected {
                reason: "服务关闭".to_string(),
            }).await;
        }

        self.clients.clear();
        self.channels.clear();

        info!("WebSocket 服务已停止");
    }

    /// 注册客户端
    pub fn register_client(&self, client: Arc<ClientConnection>) {
        self.clients.insert(client.id.clone(), client);
    }

    /// 移除客户端
    pub async fn remove_client(&self, client_id: &str) {
        if let Some((_, client)) = self.clients.remove(client_id) {
            // 从所有频道移除
            let subs = client.subscriptions.read().await;
            for channel in subs.iter() {
                if let Some(mut subscribers) = self.channels.get_mut(channel) {
                    subscribers.remove(client_id);
                }
            }
        }
    }

    /// 订阅频道
    pub async fn subscribe(&self, client_id: &str, channel: &str) -> Result<(), WebSocketError> {
        let client = self
            .clients
            .get(client_id)
            .ok_or_else(|| WebSocketError::ClientNotFound(client_id.to_string()))?;

        client.subscribe(channel).await;

        // 添加到频道订阅者列表
        let mut subscribers = self.channels.entry(channel.to_string()).or_default();
        subscribers.insert(client_id.to_string());

        Ok(())
    }

    /// 取消订阅
    pub async fn unsubscribe(&self, client_id: &str, channel: &str) -> Result<(), WebSocketError> {
        let client = self
            .clients
            .get(client_id)
            .ok_or_else(|| WebSocketError::ClientNotFound(client_id.to_string()))?;

        client.unsubscribe(channel).await;

        // 从频道订阅者列表移除
        if let Some(mut subscribers) = self.channels.get_mut(channel) {
            subscribers.remove(client_id);
        }

        Ok(())
    }

    /// 向频道广播消息
    pub async fn broadcast(&self, channel: &str, payload: serde_json::Value) -> usize {
        let subscribers = match self.channels.get(channel) {
            Some(s) => s.clone(),
            None => return 0,
        };

        let message = WsMessage::Data {
            channel: channel.to_string(),
            payload,
        };

        let mut sent_count = 0;
        for client_id in subscribers.iter() {
            if let Some(client) = self.clients.get(client_id) {
                if client.send(message.clone()).await.is_ok() {
                    sent_count += 1;
                }
            }
        }

        sent_count
    }

    /// 向特定客户端发送消息
    pub async fn send_to_client(
        &self,
        client_id: &str,
        message: WsMessage,
    ) -> Result<(), WebSocketError> {
        let client = self
            .clients
            .get(client_id)
            .ok_or_else(|| WebSocketError::ClientNotFound(client_id.to_string()))?;

        client.send(message).await
    }

    /// 发布流事件到频道
    pub async fn publish_event(
        &self,
        channel: String,
        event: StreamEvent,
    ) -> Result<(), WebSocketError> {
        self.event_sender
            .send((channel, event))
            .await
            .map_err(|e| WebSocketError::SendFailed(e.to_string()))
    }

    /// 获取事件发送器
    pub fn event_sender(&self) -> mpsc::Sender<(String, StreamEvent)> {
        self.event_sender.clone()
    }

    /// 事件分发任务
    async fn run_event_dispatcher(&self) {
        let mut receiver = {
            let mut guard = self.event_receiver.write().await;
            guard.take()
        };

        if let Some(mut rx) = receiver {
            while self.running.load(Ordering::Relaxed) {
                match rx.recv().await {
                    Some((channel, event)) => {
                        let payload = serde_json::json!({
                            "event_id": event.id,
                            "timestamp": event.timestamp.to_rfc3339(),
                            "key": event.key,
                            "data": event.payload,
                        });

                        let count = self.broadcast(&channel, payload).await;
                        debug!(channel = %channel, sent_count = count, "事件已广播");
                    }
                    None => break,
                }
            }
        }
    }

    /// 心跳检测任务
    async fn run_heartbeat_checker(&self) {
        let mut check_interval = interval(Duration::from_millis(self.config.heartbeat_interval_ms));

        while self.running.load(Ordering::Relaxed) {
            check_interval.tick().await;

            let now = chrono::Utc::now();
            let timeout = chrono::Duration::milliseconds(self.config.heartbeat_timeout_ms as i64);

            let mut dead_clients = Vec::new();

            for entry in self.clients.iter() {
                let client = entry.value();
                let last_active = *client.last_active.read().await;

                if now - last_active > timeout {
                    dead_clients.push(entry.key().clone());
                } else {
                    // 发送心跳
                    let ping = WsMessage::Ping {
                        timestamp: now.timestamp_millis(),
                    };
                    let _ = client.send(ping).await;
                }
            }

            // 移除超时的客户端
            for client_id in dead_clients {
                warn!(client_id = %client_id, "客户端心跳超时，断开连接");
                self.remove_client(&client_id).await;
            }
        }
    }

    /// 获取客户端数量
    pub fn client_count(&self) -> usize {
        self.clients.len()
    }

    /// 获取频道数量
    pub fn channel_count(&self) -> usize {
        self.channels.len()
    }

    /// 获取频道订阅者数量
    pub fn channel_subscriber_count(&self, channel: &str) -> usize {
        self.channels
            .get(channel)
            .map(|s| s.len())
            .unwrap_or(0)
    }

    /// 获取所有客户端统计
    pub async fn get_all_client_stats(&self) -> Vec<ClientStats> {
        let mut stats = Vec::new();
        for entry in self.clients.iter() {
            stats.push(entry.value().get_stats().await);
        }
        stats
    }

    /// 获取服务统计
    pub fn get_stats(&self) -> WebSocketStats {
        let total_messages_sent: u64 = self
            .clients
            .iter()
            .map(|c| c.value().messages_sent.load(Ordering::Relaxed))
            .sum();

        let total_messages_received: u64 = self
            .clients
            .iter()
            .map(|c| c.value().messages_received.load(Ordering::Relaxed))
            .sum();

        WebSocketStats {
            client_count: self.clients.len(),
            channel_count: self.channels.len(),
            total_messages_sent,
            total_messages_received,
            running: self.running.load(Ordering::Relaxed),
        }
    }
}

/// WebSocket 服务统计
#[derive(Debug, Clone, Serialize)]
pub struct WebSocketStats {
    pub client_count: usize,
    pub channel_count: usize,
    pub total_messages_sent: u64,
    pub total_messages_received: u64,
    pub running: bool,
}

/// WebSocket 应用状态
#[derive(Clone)]
pub struct WsAppState {
    pub ws_service: Arc<WebSocketService>,
}

/// WebSocket 处理器
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<WsAppState>,
    Query(params): Query<WsConnectParams>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state.ws_service, params))
}

/// 连接参数
#[derive(Debug, Deserialize)]
pub struct WsConnectParams {
    pub token: Option<String>,
    pub channels: Option<String>,
}

/// 处理 WebSocket 连接
async fn handle_socket(socket: WebSocket, service: Arc<WebSocketService>, params: WsConnectParams) {
    let client_id = uuid::Uuid::new_v4().to_string();
    let (mut sender, mut receiver) = socket.split();

    // 创建消息通道
    let (tx, mut rx) = mpsc::channel::<WsMessage>(100);

    // 创建客户端连接
    let client = Arc::new(ClientConnection::new(client_id.clone(), tx));

    // 注册客户端
    service.register_client(Arc::clone(&client));

    // 发送连接成功消息
    let connected_msg = WsMessage::Connected {
        client_id: client_id.clone(),
    };

    let connected_json = serde_json::to_string(&connected_msg).unwrap();
    if sender.send(Message::Text(connected_json.into())).await.is_err() {
        return;
    }

    // 处理初始订阅
    if let Some(channels) = params.channels {
        for channel in channels.split(',') {
            let _ = service.subscribe(&client_id, channel.trim()).await;
        }
    }

    info!(client_id = %client_id, "WebSocket 客户端已连接");

    // 启动发送任务
    let send_client = Arc::clone(&client);
    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if !send_client.is_alive() {
                break;
            }

            let json = match serde_json::to_string(&msg) {
                Ok(j) => j,
                Err(e) => {
                    error!("消息序列化失败: {}", e);
                    continue;
                }
            };

            if sender.send(Message::Text(json.into())).await.is_err() {
                break;
            }
        }
    });

    // 处理接收的消息
    let recv_client_id = client_id.clone();
    let recv_client = Arc::clone(&client);
    let recv_service = Arc::clone(&service);

    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                recv_client.touch().await;
                recv_client.messages_received.fetch_add(1, Ordering::Relaxed);

                // 解析消息
                if let Ok(ws_msg) = serde_json::from_str::<WsMessage>(&text) {
                    match ws_msg {
                        WsMessage::Subscribe { channels } => {
                            for channel in channels {
                                let _ = recv_service.subscribe(&recv_client_id, &channel).await;
                            }
                        }
                        WsMessage::Unsubscribe { channels } => {
                            for channel in channels {
                                let _ = recv_service.unsubscribe(&recv_client_id, &channel).await;
                            }
                        }
                        WsMessage::Ping { timestamp } => {
                            let pong = WsMessage::Pong { timestamp };
                            let _ = recv_client.send(pong).await;
                        }
                        WsMessage::Pong { .. } => {
                            // 更新活跃时间
                        }
                        _ => {}
                    }
                }
            }
            Ok(Message::Close(_)) => break,
            Err(e) => {
                warn!(client_id = %recv_client_id, error = %e, "WebSocket 错误");
                break;
            }
            _ => {}
        }
    }

    // 清理
    client.mark_dead();
    send_task.abort();
    service.remove_client(&client_id).await;

    info!(client_id = %client_id, "WebSocket 客户端已断开");
}

/// 创建 WebSocket 路由
pub fn create_ws_router(ws_service: Arc<WebSocketService>) -> Router {
    let state = WsAppState { ws_service };

    Router::new()
        .route("/ws", get(ws_handler))
        .route("/ws/stats", get(ws_stats_handler))
        .with_state(state)
}

/// WebSocket 统计处理器
async fn ws_stats_handler(State(state): State<WsAppState>) -> impl IntoResponse {
    let stats = state.ws_service.get_stats();
    axum::Json(stats)
}

/// 流事件推送器
pub struct StreamEventPublisher {
    ws_service: Arc<WebSocketService>,
}

impl StreamEventPublisher {
    pub fn new(ws_service: Arc<WebSocketService>) -> Self {
        Self { ws_service }
    }

    /// 发布事件到指定频道
    pub async fn publish(&self, channel: &str, event: &StreamEvent) -> Result<usize, WebSocketError> {
        let payload = serde_json::json!({
            "event_id": event.id,
            "stream_id": event.stream_id,
            "timestamp": event.timestamp.to_rfc3339(),
            "key": event.key,
            "data": event.payload,
            "metadata": {
                "partition": event.metadata.source_partition,
                "offset": event.metadata.source_offset,
            }
        });

        Ok(self.ws_service.broadcast(channel, payload).await)
    }

    /// 发布仪表盘更新
    pub async fn publish_dashboard_update(
        &self,
        dashboard_id: &str,
        widget_id: &str,
        data: serde_json::Value,
    ) -> Result<usize, WebSocketError> {
        let channel = format!("dashboard:{}", dashboard_id);
        let payload = serde_json::json!({
            "type": "widget_update",
            "dashboard_id": dashboard_id,
            "widget_id": widget_id,
            "data": data,
            "timestamp": chrono::Utc::now().to_rfc3339(),
        });

        Ok(self.ws_service.broadcast(&channel, payload).await)
    }

    /// 发布告警通知
    pub async fn publish_alert(
        &self,
        alert: serde_json::Value,
    ) -> Result<usize, WebSocketError> {
        let channel = "alerts".to_string();
        Ok(self.ws_service.broadcast(&channel, alert).await)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_client_connection() {
        let (tx, _rx) = mpsc::channel(10);
        let client = ClientConnection::new("client-1".to_string(), tx);

        client.subscribe("channel-1").await;
        assert!(client.is_subscribed("channel-1").await);

        client.unsubscribe("channel-1").await;
        assert!(!client.is_subscribed("channel-1").await);
    }

    #[tokio::test]
    async fn test_websocket_service() {
        let config = ClientConfig::default();
        let service = WebSocketService::new(config);

        // 创建模拟客户端
        let (tx, _rx) = mpsc::channel(10);
        let client = Arc::new(ClientConnection::new("client-1".to_string(), tx));

        service.register_client(Arc::clone(&client));
        assert_eq!(service.client_count(), 1);

        service.subscribe("client-1", "test-channel").await.unwrap();
        assert_eq!(service.channel_subscriber_count("test-channel"), 1);

        service.remove_client("client-1").await;
        assert_eq!(service.client_count(), 0);
    }

    #[test]
    fn test_ws_message_serialization() {
        let msg = WsMessage::Data {
            channel: "test".to_string(),
            payload: serde_json::json!({"value": 42}),
        };

        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("test"));
        assert!(json.contains("42"));
    }
}
