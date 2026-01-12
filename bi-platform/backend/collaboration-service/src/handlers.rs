//! 协作服务 HTTP API 处理器
//!
//! 提供工作空间、分享、评论、通知、告警、活动动态等 RESTful API
//!
//! ## API 概览
//!
//! ### 工作空间 API
//! - `POST /workspaces` - 创建工作空间
//! - `GET /workspaces/{id}` - 获取工作空间详情
//! - `PATCH /workspaces/{id}` - 更新工作空间
//! - `DELETE /workspaces/{id}` - 删除工作空间
//!
//! ### 分享 API
//! - `POST /shares` - 创建分享链接
//! - `POST /shares/batch` - 批量创建分享
//! - `POST /shares/users` - 分享给指定用户
//! - `GET /shares/{id}` - 获取分享详情
//!
//! ### 评论 API
//! - `POST /comments` - 创建评论
//! - `GET /comments/threads/{resource_id}/{resource_type}` - 获取评论线程
//!
//! ### 通知 API
//! - `GET /notifications` - 获取通知列表
//! - `GET /notifications/preferences` - 获取通知偏好
//! - `PUT /notifications/preferences` - 更新通知偏好
//!
//! ### 告警 API
//! - `POST /alerts/rules` - 创建告警规则
//! - `POST /alerts/{id}/evaluate` - 评估告警
//!
//! ### 活动 API
//! - `GET /activities/timeline` - 获取活动时间线
//! - `GET /activities/stats` - 获取活动统计

use crate::activity::{ActivityFilter, ActivityService};
use crate::alerts::{AlertRule, AlertService};
use crate::comments::CommentService;
use crate::models::*;
use crate::notifications::{
    BatchNotificationRequest, ExtendedNotificationPreferences, NotificationService,
    TypeNotificationSettings,
};
use crate::services::{CollaborationError, CollaborationService};
use crate::sharing::{BatchShareRequest, ShareToUsersRequest, SharingService};
use crate::websocket::{WsConnectionManager, WsState, ws_handler};
use axum::{
    Json, Router,
    extract::{Path, Query, State, WebSocketUpgrade},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, patch, post, put},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

/// 应用状态
pub struct AppState {
    pub service: CollaborationService,
    pub sharing_service: SharingService,
    pub comment_service: CommentService,
    pub notification_service: NotificationService,
    pub alert_service: AlertService,
    pub activity_service: ActivityService,
    pub ws_manager: Arc<WsConnectionManager>,
}

/// API 响应包装
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.into()),
        }
    }
}

impl CollaborationError {
    fn status_code(&self) -> StatusCode {
        match self {
            CollaborationError::WorkspaceNotFound(_) => StatusCode::NOT_FOUND,
            CollaborationError::ShareLinkNotFound(_) => StatusCode::NOT_FOUND,
            CollaborationError::CommentNotFound(_) => StatusCode::NOT_FOUND,
            CollaborationError::AlertNotFound(_) => StatusCode::NOT_FOUND,
            CollaborationError::Unauthorized(_) => StatusCode::FORBIDDEN,
            CollaborationError::InvalidRequest(_) => StatusCode::BAD_REQUEST,
            CollaborationError::RepositoryError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            CollaborationError::ShareLinkExpired => StatusCode::GONE,
            CollaborationError::ShareLinkMaxViewsReached => StatusCode::GONE,
            CollaborationError::InvalidPassword => StatusCode::UNAUTHORIZED,
        }
    }
}

/// 创建路由
pub fn create_router(state: Arc<AppState>) -> Router {
    // WebSocket 状态
    let ws_state = Arc::new(WsState {
        connection_manager: Arc::clone(&state.ws_manager),
    });

    Router::new()
        // WebSocket
        .route("/ws", get(websocket_handler))
        // 工作空间
        .route("/workspaces", post(create_workspace))
        .route("/workspaces/{id}", get(get_workspace))
        .route("/workspaces/{id}", patch(update_workspace))
        .route("/workspaces/{id}", delete(delete_workspace))
        .route("/workspaces/user/{user_id}", get(list_user_workspaces))
        .route("/workspaces/{id}/members", get(get_workspace_members))
        .route("/workspaces/{id}/members", post(invite_member))
        .route("/workspaces/{id}/members/{user_id}", delete(remove_member))
        // 分享 - 基础
        .route("/shares", post(create_share_link))
        .route("/shares/{id}", get(get_share_link))
        .route("/shares/{id}/access", post(access_share_link))
        .route("/shares/{id}", delete(delete_share_link))
        .route("/shares/resource/{resource_id}", get(list_resource_shares))
        // 分享 - 增强
        .route("/shares/batch", post(batch_share))
        .route("/shares/users", post(share_to_users))
        .route(
            "/shares/users/{resource_id}/{user_id}",
            delete(revoke_user_share),
        )
        .route("/shares/my", get(get_my_shared_resources))
        .route(
            "/shares/{resource_id}/permissions",
            get(get_resource_permissions),
        )
        .route(
            "/shares/{resource_id}/permissions",
            post(set_resource_permission),
        )
        // 评论 - 基础
        .route("/comments", post(add_comment))
        .route("/comments/{id}", get(get_comment))
        .route("/comments/{id}", patch(update_comment))
        .route("/comments/{id}", delete(delete_comment))
        .route("/comments/{id}/resolve", post(resolve_comment))
        .route("/comments/{id}/reopen", post(reopen_comment))
        .route("/comments/{id}/reactions", post(add_reaction))
        .route("/comments/{id}/reactions", delete(remove_reaction))
        .route(
            "/comments/resource/{resource_id}/{resource_type}",
            get(list_resource_comments),
        )
        // 评论 - 增强
        .route(
            "/comments/threads/{resource_id}/{resource_type}",
            get(get_comment_threads),
        )
        .route("/comments/thread/{comment_id}", get(get_comment_thread))
        .route(
            "/comments/tree/{resource_id}/{resource_type}",
            get(get_comment_tree),
        )
        .route(
            "/comments/stats/{resource_id}/{resource_type}",
            get(get_comment_stats),
        )
        // 通知 - 基础
        .route("/notifications", get(get_user_notifications))
        .route("/notifications/{id}/read", post(mark_notification_read))
        .route("/notifications/read-all", post(mark_all_notifications_read))
        .route(
            "/notifications/read-batch",
            post(mark_batch_notifications_read),
        )
        .route("/notifications/unread-count", get(get_unread_count))
        .route("/notifications/{id}", delete(delete_notification))
        // 通知 - 增强
        .route("/notifications/batch", post(send_batch_notifications))
        .route("/notifications/stats", get(get_notification_stats))
        .route("/notifications/digest", get(get_notification_digest))
        .route(
            "/notifications/preferences",
            get(get_notification_preferences),
        )
        .route(
            "/notifications/preferences",
            put(update_notification_preferences),
        )
        .route(
            "/notifications/preferences/type",
            put(update_type_notification_settings),
        )
        .route(
            "/notifications/preferences/quiet-hours",
            put(set_quiet_hours),
        )
        // 告警 - 基础
        .route("/alerts", post(create_alert))
        .route("/alerts/{id}", get(get_alert))
        .route("/alerts/{id}", put(update_alert))
        .route("/alerts/{id}", delete(delete_alert))
        .route("/alerts/{id}/trigger", post(trigger_alert))
        .route("/alerts/{id}/history", get(get_alert_history))
        // 告警 - 增强
        .route("/alerts/rules", post(create_alert_rule))
        .route("/alerts/rules", get(list_alert_rules))
        .route("/alerts/rules/{id}", get(get_alert_rule))
        .route("/alerts/rules/{id}", put(update_alert_rule))
        .route("/alerts/rules/{id}", delete(delete_alert_rule))
        .route("/alerts/rules/{id}/toggle", post(toggle_alert_rule))
        .route("/alerts/{id}/evaluate", post(evaluate_alert))
        .route("/alerts/{id}/status", get(get_alert_status))
        .route("/alerts/{id}/executions", get(get_alert_executions))
        .route("/alerts/{id}/silence", post(silence_alert))
        .route("/alerts/{id}/acknowledge", post(acknowledge_alert))
        .route("/alerts/summary", get(get_alert_summary))
        // 活动动态
        .route("/activities", get(query_activities))
        .route(
            "/activities/timeline/user/{user_id}",
            get(get_user_timeline),
        )
        .route(
            "/activities/timeline/resource/{resource_id}/{resource_type}",
            get(get_resource_timeline),
        )
        .route("/activities/timeline/grouped", get(get_grouped_timeline))
        .route("/activities/stats", get(get_activity_stats))
        .route("/activities", post(record_activity))
        // 健康检查
        .route("/health", get(health_check))
        .with_state(state)
}

// ==================== WebSocket 处理器 ====================

async fn websocket_handler(
    ws: WebSocketUpgrade,
    Query(query): Query<crate::websocket::WsConnectQuery>,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    let ws_state = Arc::new(WsState {
        connection_manager: Arc::clone(&state.ws_manager),
    });
    ws_handler(ws, Query(query), State(ws_state)).await
}

// ==================== 工作空间处理器 ====================

#[derive(Debug, Deserialize)]
pub struct CreateWorkspaceRequest {
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    pub owner_id: String,
    pub workspace_type: WorkspaceType,
}

async fn create_workspace(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateWorkspaceRequest>,
) -> impl IntoResponse {
    match state
        .service
        .create_workspace(
            &req.tenant_id,
            &req.name,
            req.description,
            &req.owner_id,
            req.workspace_type,
        )
        .await
    {
        Ok(workspace) => (StatusCode::CREATED, Json(ApiResponse::success(workspace))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Workspace>::error(e.to_string())),
        ),
    }
}

async fn get_workspace(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_workspace(&id).await {
        Ok(workspace) => (StatusCode::OK, Json(ApiResponse::success(workspace))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Workspace>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateWorkspaceRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub settings: Option<WorkspaceSettings>,
}

async fn update_workspace(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<UpdateWorkspaceRequest>,
) -> impl IntoResponse {
    match state
        .service
        .update_workspace(&id, req.name, req.description, req.settings)
        .await
    {
        Ok(workspace) => (StatusCode::OK, Json(ApiResponse::success(workspace))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Workspace>::error(e.to_string())),
        ),
    }
}

async fn delete_workspace(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_workspace(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

async fn list_user_workspaces(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
) -> impl IntoResponse {
    match state.service.list_user_workspaces(&user_id).await {
        Ok(workspaces) => (StatusCode::OK, Json(ApiResponse::success(workspaces))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Vec<Workspace>>::error(e.to_string())),
        ),
    }
}

async fn get_workspace_members(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_workspace_members(&id).await {
        Ok(members) => (StatusCode::OK, Json(ApiResponse::success(members))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Vec<WorkspaceMember>>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct InviteMemberRequest {
    pub user_id: String,
    pub role: WorkspaceRole,
    pub invited_by: String,
}

async fn invite_member(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    Json(req): Json<InviteMemberRequest>,
) -> impl IntoResponse {
    match state
        .service
        .invite_member(&workspace_id, &req.user_id, req.role, &req.invited_by)
        .await
    {
        Ok(member) => (StatusCode::CREATED, Json(ApiResponse::success(member))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<WorkspaceMember>::error(e.to_string())),
        ),
    }
}

async fn remove_member(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, user_id)): Path<(String, String)>,
) -> impl IntoResponse {
    match state.service.remove_member(&workspace_id, &user_id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

// ==================== 分享处理器 ====================

#[derive(Debug, Deserialize)]
pub struct CreateShareLinkRequest {
    pub resource_id: String,
    pub resource_type: ResourceType,
    pub created_by: String,
    pub share_type: ShareType,
    pub permission: Permission,
    pub password: Option<String>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    pub max_views: Option<i32>,
}

async fn create_share_link(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateShareLinkRequest>,
) -> impl IntoResponse {
    match state
        .service
        .create_share_link(
            &req.resource_id,
            req.resource_type,
            &req.created_by,
            req.share_type,
            req.permission,
            req.password,
            req.expires_at,
            req.max_views,
        )
        .await
    {
        Ok(link) => (StatusCode::CREATED, Json(ApiResponse::success(link))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<ShareLink>::error(e.to_string())),
        ),
    }
}

async fn get_share_link(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_share_link(&id).await {
        Ok(link) => (StatusCode::OK, Json(ApiResponse::success(link))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<ShareLink>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct AccessShareLinkRequest {
    pub password: Option<String>,
    pub accessor_id: Option<String>,
    pub accessor_ip: String,
    pub user_agent: Option<String>,
}

async fn access_share_link(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<AccessShareLinkRequest>,
) -> impl IntoResponse {
    match state
        .service
        .access_share_link(
            &id,
            req.password.as_deref(),
            req.accessor_id.as_deref(),
            &req.accessor_ip,
            req.user_agent.as_deref(),
        )
        .await
    {
        Ok(link) => (StatusCode::OK, Json(ApiResponse::success(link))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<ShareLink>::error(e.to_string())),
        ),
    }
}

async fn delete_share_link(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_share_link(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

async fn list_resource_shares(
    State(state): State<Arc<AppState>>,
    Path(resource_id): Path<String>,
) -> impl IntoResponse {
    match state.service.list_resource_shares(&resource_id).await {
        Ok(shares) => (StatusCode::OK, Json(ApiResponse::success(shares))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Vec<ShareLink>>::error(e.to_string())),
        ),
    }
}

// ==================== 评论处理器 ====================

#[derive(Debug, Deserialize)]
pub struct AddCommentRequest {
    pub resource_id: String,
    pub resource_type: ResourceType,
    pub author_id: String,
    pub content: String,
    pub parent_id: Option<String>,
    #[serde(default)]
    pub mentions: Vec<String>,
}

async fn add_comment(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AddCommentRequest>,
) -> impl IntoResponse {
    match state
        .service
        .add_comment(
            &req.resource_id,
            req.resource_type,
            &req.author_id,
            &req.content,
            req.parent_id,
            req.mentions,
        )
        .await
    {
        Ok(comment) => (StatusCode::CREATED, Json(ApiResponse::success(comment))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Comment>::error(e.to_string())),
        ),
    }
}

async fn get_comment(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_comment(&id).await {
        Ok(comment) => (StatusCode::OK, Json(ApiResponse::success(comment))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Comment>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateCommentRequest {
    pub content: String,
}

async fn update_comment(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<UpdateCommentRequest>,
) -> impl IntoResponse {
    match state.service.update_comment(&id, &req.content).await {
        Ok(comment) => (StatusCode::OK, Json(ApiResponse::success(comment))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Comment>::error(e.to_string())),
        ),
    }
}

async fn delete_comment(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_comment(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct ResolveCommentRequest {
    pub resolved_by: String,
}

async fn resolve_comment(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<ResolveCommentRequest>,
) -> impl IntoResponse {
    match state.service.resolve_comment(&id, &req.resolved_by).await {
        Ok(comment) => (StatusCode::OK, Json(ApiResponse::success(comment))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Comment>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct AddReactionRequest {
    pub user_id: String,
    pub emoji: String,
}

async fn add_reaction(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<AddReactionRequest>,
) -> impl IntoResponse {
    match state
        .service
        .add_reaction(&id, &req.user_id, &req.emoji)
        .await
    {
        Ok(()) => (StatusCode::CREATED, Json(ApiResponse::success(()))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

async fn list_resource_comments(
    State(state): State<Arc<AppState>>,
    Path((resource_id, resource_type)): Path<(String, String)>,
) -> impl IntoResponse {
    let resource_type = match resource_type.as_str() {
        "dashboard" => ResourceType::Dashboard,
        "report" => ResourceType::Report,
        "dataset" => ResourceType::Dataset,
        "datasource" => ResourceType::DataSource,
        "chart" => ResourceType::Chart,
        "folder" => ResourceType::Folder,
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse::<Vec<Comment>>::error("无效的资源类型")),
            );
        }
    };

    match state
        .service
        .list_resource_comments(&resource_id, resource_type)
        .await
    {
        Ok(comments) => (StatusCode::OK, Json(ApiResponse::success(comments))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Vec<Comment>>::error(e.to_string())),
        ),
    }
}

// ==================== 通知处理器 ====================

#[derive(Debug, Deserialize)]
pub struct GetNotificationsQuery {
    pub user_id: String,
    #[serde(default)]
    pub unread_only: bool,
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    50
}

async fn get_user_notifications(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetNotificationsQuery>,
) -> impl IntoResponse {
    match state
        .service
        .get_user_notifications(&query.user_id, query.unread_only, query.limit)
        .await
    {
        Ok(notifications) => (StatusCode::OK, Json(ApiResponse::success(notifications))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Vec<Notification>>::error(e.to_string())),
        ),
    }
}

async fn mark_notification_read(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.mark_notification_read(&id).await {
        Ok(notification) => (StatusCode::OK, Json(ApiResponse::success(notification))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Notification>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct MarkAllReadRequest {
    pub user_id: String,
}

async fn mark_all_notifications_read(
    State(state): State<Arc<AppState>>,
    Json(req): Json<MarkAllReadRequest>,
) -> impl IntoResponse {
    match state
        .service
        .mark_all_notifications_read(&req.user_id)
        .await
    {
        Ok(count) => (StatusCode::OK, Json(ApiResponse::success(count))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<usize>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetUnreadCountQuery {
    pub user_id: String,
}

async fn get_unread_count(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetUnreadCountQuery>,
) -> impl IntoResponse {
    match state
        .service
        .get_unread_notification_count(&query.user_id)
        .await
    {
        Ok(count) => (StatusCode::OK, Json(ApiResponse::success(count))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<usize>::error(e.to_string())),
        ),
    }
}

// ==================== 告警处理器 ====================

#[derive(Debug, Deserialize)]
pub struct CreateAlertRequest {
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    pub resource_id: String,
    pub resource_type: ResourceType,
    pub owner_id: String,
    pub condition: AlertCondition,
    pub schedule: ScheduleConfig,
    pub recipients: Vec<String>,
}

async fn create_alert(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateAlertRequest>,
) -> impl IntoResponse {
    match state
        .service
        .create_alert(
            &req.tenant_id,
            &req.name,
            req.description,
            &req.resource_id,
            req.resource_type,
            &req.owner_id,
            req.condition,
            req.schedule,
            req.recipients,
        )
        .await
    {
        Ok(alert) => (StatusCode::CREATED, Json(ApiResponse::success(alert))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<DataAlert>::error(e.to_string())),
        ),
    }
}

async fn get_alert(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_alert(&id).await {
        Ok(alert) => (StatusCode::OK, Json(ApiResponse::success(alert))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<DataAlert>::error(e.to_string())),
        ),
    }
}

async fn update_alert(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(alert): Json<DataAlert>,
) -> impl IntoResponse {
    if alert.id != id {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<DataAlert>::error("ID 不匹配")),
        );
    }

    match state.service.update_alert(alert).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<DataAlert>::error(e.to_string())),
        ),
    }
}

async fn delete_alert(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_alert(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct TriggerAlertRequest {
    pub condition_value: serde_json::Value,
}

async fn trigger_alert(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<TriggerAlertRequest>,
) -> impl IntoResponse {
    match state.service.trigger_alert(&id, req.condition_value).await {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetAlertHistoryQuery {
    #[serde(default = "default_history_limit")]
    pub limit: usize,
}

fn default_history_limit() -> usize {
    100
}

async fn get_alert_history(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<GetAlertHistoryQuery>,
) -> impl IntoResponse {
    match state.service.get_alert_history(&id, query.limit).await {
        Ok(history) => (StatusCode::OK, Json(ApiResponse::success(history))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<Vec<AlertHistory>>::error(e.to_string())),
        ),
    }
}

// ==================== 分享增强处理器 ====================

async fn batch_share(
    State(state): State<Arc<AppState>>,
    Json(req): Json<BatchShareRequest>,
) -> impl IntoResponse {
    // 从请求头获取创建者 ID（实际应从认证中获取）
    let created_by = "system";
    match state.sharing_service.batch_share(req, created_by).await {
        Ok(result) => (StatusCode::CREATED, Json(ApiResponse::success(result))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<crate::sharing::BatchShareResult>::error(
                e.to_string(),
            )),
        ),
    }
}

async fn share_to_users(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ShareToUsersRequest>,
) -> impl IntoResponse {
    let shared_by = "system";
    match state.sharing_service.share_to_users(req, shared_by).await {
        Ok(shares) => (StatusCode::CREATED, Json(ApiResponse::success(shares))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<crate::sharing::UserShare>>::error(
                e.to_string(),
            )),
        ),
    }
}

async fn revoke_user_share(
    State(state): State<Arc<AppState>>,
    Path((resource_id, user_id)): Path<(String, String)>,
) -> impl IntoResponse {
    match state
        .sharing_service
        .revoke_user_share(&resource_id, &user_id)
        .await
    {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetMySharedQuery {
    pub user_id: String,
}

async fn get_my_shared_resources(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetMySharedQuery>,
) -> impl IntoResponse {
    match state
        .sharing_service
        .get_my_shared_resources(&query.user_id)
        .await
    {
        Ok(shares) => (StatusCode::OK, Json(ApiResponse::success(shares))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<crate::sharing::UserShare>>::error(
                e.to_string(),
            )),
        ),
    }
}

async fn get_resource_permissions(
    State(state): State<Arc<AppState>>,
    Path(resource_id): Path<String>,
) -> impl IntoResponse {
    match state.sharing_service.get_permissions(&resource_id).await {
        Ok(perms) => (StatusCode::OK, Json(ApiResponse::success(perms))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<ResourcePermission>>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct SetPermissionRequest {
    pub grantee_type: GranteeType,
    pub grantee_id: String,
    pub permission: Permission,
    pub granted_by: String,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

async fn set_resource_permission(
    State(state): State<Arc<AppState>>,
    Path(resource_id): Path<String>,
    Json(req): Json<SetPermissionRequest>,
) -> impl IntoResponse {
    match state
        .sharing_service
        .set_permission(
            &resource_id,
            req.grantee_type,
            &req.grantee_id,
            req.permission,
            &req.granted_by,
            req.expires_at,
        )
        .await
    {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

// ==================== 评论增强处理器 ====================

async fn reopen_comment(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.comment_service.reopen_comment(&id).await {
        Ok(comment) => (StatusCode::OK, Json(ApiResponse::success(comment))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Comment>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct RemoveReactionRequest {
    pub user_id: String,
    pub emoji: String,
}

async fn remove_reaction(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<RemoveReactionRequest>,
) -> impl IntoResponse {
    match state
        .comment_service
        .remove_reaction(&id, &req.user_id, &req.emoji)
        .await
    {
        Ok(comment) => (StatusCode::OK, Json(ApiResponse::success(comment))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Comment>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetThreadsQuery {
    #[serde(default)]
    pub include_resolved: bool,
}

async fn get_comment_threads(
    State(state): State<Arc<AppState>>,
    Path((resource_id, resource_type)): Path<(String, String)>,
    Query(query): Query<GetThreadsQuery>,
) -> impl IntoResponse {
    let resource_type = match parse_resource_type(&resource_type) {
        Ok(t) => t,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse::<Vec<crate::comments::CommentThread>>::error(e)),
            );
        }
    };

    match state
        .comment_service
        .get_resource_threads(&resource_id, resource_type, query.include_resolved)
        .await
    {
        Ok(threads) => (StatusCode::OK, Json(ApiResponse::success(threads))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<crate::comments::CommentThread>>::error(
                e.to_string(),
            )),
        ),
    }
}

async fn get_comment_thread(
    State(state): State<Arc<AppState>>,
    Path(comment_id): Path<String>,
) -> impl IntoResponse {
    match state.comment_service.get_thread(&comment_id).await {
        Ok(thread) => (StatusCode::OK, Json(ApiResponse::success(thread))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<crate::comments::CommentThread>::error(
                e.to_string(),
            )),
        ),
    }
}

async fn get_comment_tree(
    State(state): State<Arc<AppState>>,
    Path((resource_id, resource_type)): Path<(String, String)>,
) -> impl IntoResponse {
    let resource_type = match parse_resource_type(&resource_type) {
        Ok(t) => t,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse::<Vec<crate::comments::CommentTreeNode>>::error(
                    e,
                )),
            );
        }
    };

    match state
        .comment_service
        .build_comment_tree(&resource_id, resource_type)
        .await
    {
        Ok(tree) => (StatusCode::OK, Json(ApiResponse::success(tree))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<crate::comments::CommentTreeNode>>::error(
                e.to_string(),
            )),
        ),
    }
}

async fn get_comment_stats(
    State(state): State<Arc<AppState>>,
    Path((resource_id, resource_type)): Path<(String, String)>,
) -> impl IntoResponse {
    let resource_type = match parse_resource_type(&resource_type) {
        Ok(t) => t,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse::<crate::comments::CommentStats>::error(e)),
            );
        }
    };

    match state
        .comment_service
        .get_resource_comment_stats(&resource_id, resource_type)
        .await
    {
        Ok(stats) => (StatusCode::OK, Json(ApiResponse::success(stats))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<crate::comments::CommentStats>::error(
                e.to_string(),
            )),
        ),
    }
}

fn parse_resource_type(s: &str) -> Result<ResourceType, String> {
    match s.to_lowercase().as_str() {
        "dashboard" => Ok(ResourceType::Dashboard),
        "report" => Ok(ResourceType::Report),
        "dataset" => Ok(ResourceType::Dataset),
        "datasource" => Ok(ResourceType::DataSource),
        "chart" => Ok(ResourceType::Chart),
        "folder" => Ok(ResourceType::Folder),
        _ => Err("无效的资源类型".to_string()),
    }
}

// ==================== 通知增强处理器 ====================

#[derive(Debug, Deserialize)]
pub struct MarkBatchReadRequest {
    pub ids: Vec<String>,
}

async fn mark_batch_notifications_read(
    State(state): State<Arc<AppState>>,
    Json(req): Json<MarkBatchReadRequest>,
) -> impl IntoResponse {
    match state
        .notification_service
        .mark_batch_as_read(&req.ids)
        .await
    {
        Ok(count) => (StatusCode::OK, Json(ApiResponse::success(count))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<usize>::error(e.to_string())),
        ),
    }
}

async fn delete_notification(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.notification_service.delete_notification(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct SendBatchNotificationsRequest {
    pub tenant_id: String,
    #[serde(flatten)]
    pub request: BatchNotificationRequest,
}

async fn send_batch_notifications(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SendBatchNotificationsRequest>,
) -> impl IntoResponse {
    match state
        .notification_service
        .send_batch_notifications(&req.tenant_id, req.request)
        .await
    {
        Ok(notifications) => (
            StatusCode::CREATED,
            Json(ApiResponse::success(notifications)),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<Notification>>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetNotificationStatsQuery {
    pub user_id: String,
}

async fn get_notification_stats(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetNotificationStatsQuery>,
) -> impl IntoResponse {
    match state
        .notification_service
        .get_notification_stats(&query.user_id)
        .await
    {
        Ok(stats) => (StatusCode::OK, Json(ApiResponse::success(stats))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<crate::notifications::NotificationStats>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetDigestQuery {
    pub user_id: String,
    #[serde(default = "default_digest_period")]
    pub period: String,
}

fn default_digest_period() -> String {
    "daily".to_string()
}

async fn get_notification_digest(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetDigestQuery>,
) -> impl IntoResponse {
    let period = match query.period.as_str() {
        "hourly" => crate::notifications::DigestPeriod::Hourly,
        "weekly" => crate::notifications::DigestPeriod::Weekly,
        _ => crate::notifications::DigestPeriod::Daily,
    };

    match state
        .notification_service
        .generate_digest(&query.user_id, period)
        .await
    {
        Ok(digest) => (StatusCode::OK, Json(ApiResponse::success(digest))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<crate::notifications::NotificationDigest>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetPreferencesQuery {
    pub user_id: String,
}

async fn get_notification_preferences(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetPreferencesQuery>,
) -> impl IntoResponse {
    match state
        .notification_service
        .get_preferences(&query.user_id)
        .await
    {
        Ok(prefs) => (StatusCode::OK, Json(ApiResponse::success(prefs))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<ExtendedNotificationPreferences>::error(
                e.to_string(),
            )),
        ),
    }
}

async fn update_notification_preferences(
    State(state): State<Arc<AppState>>,
    Json(prefs): Json<ExtendedNotificationPreferences>,
) -> impl IntoResponse {
    match state.notification_service.update_preferences(prefs).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<ExtendedNotificationPreferences>::error(
                e.to_string(),
            )),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateTypeSettingsRequest {
    pub user_id: String,
    pub notification_type: NotificationType,
    pub settings: TypeNotificationSettings,
}

async fn update_type_notification_settings(
    State(state): State<Arc<AppState>>,
    Json(req): Json<UpdateTypeSettingsRequest>,
) -> impl IntoResponse {
    match state
        .notification_service
        .update_type_settings(&req.user_id, req.notification_type, req.settings)
        .await
    {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct SetQuietHoursRequest {
    pub user_id: String,
    pub quiet_hours: Option<QuietHours>,
}

async fn set_quiet_hours(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SetQuietHoursRequest>,
) -> impl IntoResponse {
    match state
        .notification_service
        .set_quiet_hours(&req.user_id, req.quiet_hours)
        .await
    {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

// ==================== 告警增强处理器 ====================

async fn create_alert_rule(
    State(state): State<Arc<AppState>>,
    Json(rule): Json<AlertRule>,
) -> impl IntoResponse {
    match state.alert_service.create_alert_rule(rule).await {
        Ok(created) => (StatusCode::CREATED, Json(ApiResponse::success(created))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<AlertRule>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct ListAlertRulesQuery {
    pub tenant_id: String,
}

async fn list_alert_rules(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListAlertRulesQuery>,
) -> impl IntoResponse {
    match state.alert_service.list_alert_rules(&query.tenant_id).await {
        Ok(rules) => (StatusCode::OK, Json(ApiResponse::success(rules))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<AlertRule>>::error(e.to_string())),
        ),
    }
}

async fn get_alert_rule(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.alert_service.get_alert_rule(&id).await {
        Ok(rule) => (StatusCode::OK, Json(ApiResponse::success(rule))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<AlertRule>::error(e.to_string())),
        ),
    }
}

async fn update_alert_rule(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(rule): Json<AlertRule>,
) -> impl IntoResponse {
    if rule.id != id {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<AlertRule>::error("ID 不匹配")),
        );
    }

    match state.alert_service.update_alert_rule(rule).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<AlertRule>::error(e.to_string())),
        ),
    }
}

async fn delete_alert_rule(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.alert_service.delete_alert_rule(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct ToggleAlertRequest {
    pub enabled: bool,
}

async fn toggle_alert_rule(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<ToggleAlertRequest>,
) -> impl IntoResponse {
    match state.alert_service.toggle_alert(&id, req.enabled).await {
        Ok(rule) => (StatusCode::OK, Json(ApiResponse::success(rule))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<AlertRule>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct EvaluateAlertRequest {
    pub data: HashMap<String, serde_json::Value>,
}

async fn evaluate_alert(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<EvaluateAlertRequest>,
) -> impl IntoResponse {
    match state.alert_service.evaluate_alert(&id, req.data).await {
        Ok(result) => (StatusCode::OK, Json(ApiResponse::success(result))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<crate::alerts::AlertExecutionResult>::error(
                e.to_string(),
            )),
        ),
    }
}

async fn get_alert_status(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.alert_service.get_alert_status(&id).await {
        Ok(status) => (StatusCode::OK, Json(ApiResponse::success(status))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<crate::alerts::AlertState>::error(
                e.to_string(),
            )),
        ),
    }
}

async fn get_alert_executions(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<GetAlertHistoryQuery>,
) -> impl IntoResponse {
    match state
        .alert_service
        .get_execution_history(&id, query.limit)
        .await
    {
        Ok(executions) => (StatusCode::OK, Json(ApiResponse::success(executions))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<crate::alerts::AlertExecutionResult>>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct SilenceAlertRequest {
    pub duration_minutes: i32,
}

async fn silence_alert(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<SilenceAlertRequest>,
) -> impl IntoResponse {
    match state
        .alert_service
        .silence_alert(&id, req.duration_minutes)
        .await
    {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct AcknowledgeAlertRequest {
    pub user_id: String,
}

async fn acknowledge_alert(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<AcknowledgeAlertRequest>,
) -> impl IntoResponse {
    match state
        .alert_service
        .acknowledge_alert(&id, &req.user_id)
        .await
    {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetAlertSummaryQuery {
    pub tenant_id: String,
}

async fn get_alert_summary(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetAlertSummaryQuery>,
) -> impl IntoResponse {
    match state
        .alert_service
        .get_alert_summary(&query.tenant_id)
        .await
    {
        Ok(summary) => (StatusCode::OK, Json(ApiResponse::success(summary))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<crate::alerts::AlertSummary>::error(
                e.to_string(),
            )),
        ),
    }
}

// ==================== 活动动态处理器 ====================

#[derive(Debug, Deserialize)]
pub struct QueryActivitiesParams {
    pub user_id: Option<String>,
    pub tenant_id: Option<String>,
    pub resource_type: Option<String>,
    pub resource_id: Option<String>,
    pub action: Option<String>,
    #[serde(default = "default_activity_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
}

fn default_activity_limit() -> usize {
    50
}

async fn query_activities(
    State(state): State<Arc<AppState>>,
    Query(params): Query<QueryActivitiesParams>,
) -> impl IntoResponse {
    let resource_type = params
        .resource_type
        .as_ref()
        .and_then(|s| parse_resource_type(s).ok());
    let action = params
        .action
        .as_ref()
        .and_then(|s| parse_activity_action(s));

    let filter = ActivityFilter {
        user_id: params.user_id,
        tenant_id: params.tenant_id,
        resource_type,
        resource_id: params.resource_id,
        action,
        start_time: None,
        end_time: None,
        workspace_id: None,
    };

    match state
        .activity_service
        .query_activities(filter, params.limit, params.offset)
        .await
    {
        Ok(activities) => (StatusCode::OK, Json(ApiResponse::success(activities))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<ActivityLog>>::error(e.to_string())),
        ),
    }
}

fn parse_activity_action(s: &str) -> Option<ActivityAction> {
    match s.to_lowercase().as_str() {
        "create" => Some(ActivityAction::Create),
        "read" => Some(ActivityAction::Read),
        "update" => Some(ActivityAction::Update),
        "delete" => Some(ActivityAction::Delete),
        "share" => Some(ActivityAction::Share),
        "unshare" => Some(ActivityAction::Unshare),
        "comment" => Some(ActivityAction::Comment),
        "export" => Some(ActivityAction::Export),
        "subscribe" => Some(ActivityAction::Subscribe),
        "unsubscribe" => Some(ActivityAction::Unsubscribe),
        "move" => Some(ActivityAction::Move),
        "copy" => Some(ActivityAction::Copy),
        _ => None,
    }
}

#[derive(Debug, Deserialize)]
pub struct GetUserTimelineQuery {
    #[serde(default = "default_activity_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
}

async fn get_user_timeline(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
    Query(query): Query<GetUserTimelineQuery>,
) -> impl IntoResponse {
    match state
        .activity_service
        .get_user_timeline(&user_id, query.limit, query.offset)
        .await
    {
        Ok(timeline) => (StatusCode::OK, Json(ApiResponse::success(timeline))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<crate::activity::TimelineItem>>::error(
                e.to_string(),
            )),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetResourceTimelineQuery {
    #[serde(default = "default_activity_limit")]
    pub limit: usize,
}

async fn get_resource_timeline(
    State(state): State<Arc<AppState>>,
    Path((resource_id, resource_type)): Path<(String, String)>,
    Query(query): Query<GetResourceTimelineQuery>,
) -> impl IntoResponse {
    let resource_type = match parse_resource_type(&resource_type) {
        Ok(t) => t,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse::<Vec<crate::activity::TimelineItem>>::error(e)),
            );
        }
    };

    match state
        .activity_service
        .get_resource_timeline(&resource_id, resource_type, query.limit)
        .await
    {
        Ok(timeline) => (StatusCode::OK, Json(ApiResponse::success(timeline))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<crate::activity::TimelineItem>>::error(
                e.to_string(),
            )),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetGroupedTimelineQuery {
    pub tenant_id: String,
    #[serde(default = "default_timeline_days")]
    pub days: i64,
}

fn default_timeline_days() -> i64 {
    7
}

async fn get_grouped_timeline(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetGroupedTimelineQuery>,
) -> impl IntoResponse {
    match state
        .activity_service
        .get_tenant_timeline_grouped(&query.tenant_id, query.days)
        .await
    {
        Ok(timeline) => (StatusCode::OK, Json(ApiResponse::success(timeline))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<Vec<crate::activity::GroupedTimeline>>::error(
                e.to_string(),
            )),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetActivityStatsQuery {
    pub tenant_id: String,
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
}

async fn get_activity_stats(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetActivityStatsQuery>,
) -> impl IntoResponse {
    match state
        .activity_service
        .get_activity_stats(&query.tenant_id, query.start_time, query.end_time)
        .await
    {
        Ok(stats) => (StatusCode::OK, Json(ApiResponse::success(stats))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<crate::activity::ActivityStats>::error(
                e.to_string(),
            )),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct RecordActivityRequest {
    pub tenant_id: String,
    pub user_id: String,
    pub action: ActivityAction,
    pub resource_type: ResourceType,
    pub resource_id: String,
    pub resource_name: String,
    #[serde(default)]
    pub details: HashMap<String, serde_json::Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

async fn record_activity(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RecordActivityRequest>,
) -> impl IntoResponse {
    match state
        .activity_service
        .record_activity(
            &req.tenant_id,
            &req.user_id,
            req.action,
            req.resource_type,
            &req.resource_id,
            &req.resource_name,
            req.details,
            req.ip_address,
            req.user_agent,
        )
        .await
    {
        Ok(activity) => (StatusCode::CREATED, Json(ApiResponse::success(activity))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<ActivityLog>::error(e.to_string())),
        ),
    }
}

// ==================== 健康检查 ====================

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
    pub websocket_connections: usize,
}

async fn health_check(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let ws_connections = state.ws_manager.total_connection_count().await;

    Json(HealthResponse {
        status: "healthy".to_string(),
        service: "collaboration-service".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        websocket_connections: ws_connections,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::activity::ActivityRepository;
    use crate::alerts::AlertRepository;
    use crate::comments::CommentRepository;
    use crate::notifications::NotificationRepository;
    use crate::repositories::Repositories;
    use crate::sharing::SharingRepository;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn create_test_app() -> Router {
        let repositories = Repositories::new();
        let service = CollaborationService::new(&repositories);
        let sharing_service = SharingService::new(Arc::new(SharingRepository::new()));
        let comment_service = CommentService::new(Arc::new(CommentRepository::new()));
        let notification_service =
            NotificationService::new(Arc::new(NotificationRepository::new()));
        let alert_service = AlertService::new(Arc::new(AlertRepository::new()));
        let activity_service = ActivityService::new(Arc::new(ActivityRepository::new()));
        let ws_manager = Arc::new(WsConnectionManager::new());
        let state = Arc::new(AppState {
            service,
            sharing_service,
            comment_service,
            notification_service,
            alert_service,
            activity_service,
            ws_manager,
        });
        create_router(state)
    }

    #[tokio::test]
    async fn test_health_check() {
        let app = create_test_app();

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_create_workspace() {
        let app = create_test_app();

        let req_body = serde_json::json!({
            "tenant_id": "tenant-1",
            "name": "Test Workspace",
            "description": "A test workspace",
            "owner_id": "user-1",
            "workspace_type": "team"
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/workspaces")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_string(&req_body).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
    }
}
