//! RBAC HTTP Handlers
//!
//! 提供角色和权限管理的 API 端点

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::service::{RbacService, RbacError, CreateRoleRequest, UpdateRoleRequest};
use crate::AppState;

// 默认租户 ID（TODO: 从 JWT token 获取）
fn get_default_tenant_id() -> Uuid {
    // 使用一个固定的默认租户 ID，实际应该从用户 token 获取
    Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap_or_else(|_| Uuid::nil())
}

/// API 错误响应
#[derive(Debug, Serialize)]
pub struct ApiErrorResponse {
    pub success: bool,
    pub error: String,
}

impl IntoResponse for RbacError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match &self {
            RbacError::RoleNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            RbacError::RoleNameExists(_) => (StatusCode::CONFLICT, self.to_string()),
            RbacError::CannotDeleteSystemRole => (StatusCode::FORBIDDEN, self.to_string()),
            RbacError::TemplateNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            RbacError::ValidationError(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            RbacError::DatabaseError(_) => (StatusCode::INTERNAL_SERVER_ERROR, "数据库错误".to_string()),
        };

        (status, Json(ApiErrorResponse { success: false, error: message })).into_response()
    }
}

// ============================================================================
// 请求/响应 DTOs
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct PaginationQuery {
    pub page: Option<u32>,
    #[serde(rename = "pageSize")]
    pub page_size: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct CreateRoleBody {
    pub name: String,
    pub description: Option<String>,
    pub permissions: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateRoleBody {
    pub name: Option<String>,
    pub description: Option<String>,
    pub permissions: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct AssignUsersBody {
    pub user_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AssignRolesBody {
    pub role_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ApplyTemplateBody {
    pub template_id: String,
}

#[derive(Debug, Deserialize)]
pub struct GrantPermissionBody {
    pub resource_type: String,
    pub resource_id: String,
    pub principal_type: String,
    pub principal_id: String,
    pub permission: String,
}

#[derive(Debug, Deserialize)]
pub struct BatchGrantPermissionBody {
    pub permissions: Vec<GrantPermissionBody>,
}

#[derive(Debug, Deserialize)]
pub struct CheckPermissionBody {
    pub resource_type: String,
    pub resource_id: String,
    pub permission: String,
}

#[derive(Debug, Deserialize)]
pub struct BatchCheckPermissionBody {
    pub checks: Vec<CheckPermissionBody>,
}

// ============================================================================
// 角色管理 Handlers
// ============================================================================

/// 获取角色列表
pub async fn list_roles(
    State(state): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> Result<impl IntoResponse, RbacError> {
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(100);
    let tenant_id = get_default_tenant_id();

    let result = state.rbac_service.list_roles(tenant_id, page, page_size).await?;
    Ok(Json(result))
}

/// 创建角色
pub async fn create_role(
    State(state): State<AppState>,
    Json(body): Json<CreateRoleBody>,
) -> Result<impl IntoResponse, RbacError> {
    let request = CreateRoleRequest {
        name: body.name,
        description: body.description,
        permissions: body.permissions.unwrap_or_default(),
    };

    let role = state.rbac_service.create_role(get_default_tenant_id(), request, None).await?;
    Ok((StatusCode::CREATED, Json(role)))
}

/// 获取单个角色
pub async fn get_role(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, RbacError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|_| RbacError::ValidationError("无效的 ID 格式".to_string()))?;

    let role = state.rbac_service.get_role(uuid).await?;
    Ok(Json(role))
}

/// 更新角色
pub async fn update_role(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UpdateRoleBody>,
) -> Result<impl IntoResponse, RbacError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|_| RbacError::ValidationError("无效的 ID 格式".to_string()))?;

    let request = UpdateRoleRequest {
        name: body.name,
        description: body.description,
        permissions: body.permissions,
    };

    let role = state.rbac_service.update_role(uuid, request, None).await?;
    Ok(Json(role))
}

/// 删除角色
pub async fn delete_role(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, RbacError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|_| RbacError::ValidationError("无效的 ID 格式".to_string()))?;

    state.rbac_service.delete_role(uuid).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// 批量删除角色
pub async fn batch_delete_roles(
    State(state): State<AppState>,
    Json(body): Json<Vec<String>>,
) -> Result<impl IntoResponse, RbacError> {
    for id in body {
        let uuid = Uuid::parse_str(&id)
            .map_err(|_| RbacError::ValidationError("无效的 ID 格式".to_string()))?;
        state.rbac_service.delete_role(uuid).await?;
    }
    Ok(Json(serde_json::json!({ "success": true })))
}

/// 复制角色
pub async fn duplicate_role(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, RbacError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|_| RbacError::ValidationError("无效的 ID 格式".to_string()))?;

    let role = state.rbac_service.duplicate_role(uuid, None).await?;
    Ok((StatusCode::CREATED, Json(role)))
}

// ============================================================================
// 用户角色分配 Handlers
// ============================================================================

/// 获取角色分配列表
pub async fn list_role_assignments(
    State(state): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> Result<impl IntoResponse, RbacError> {
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);

    let result = state.rbac_service.list_role_assignments(get_default_tenant_id(), page, page_size).await?;
    Ok(Json(result))
}

/// 获取角色的用户列表
pub async fn list_role_users(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<PaginationQuery>,
) -> Result<impl IntoResponse, RbacError> {
    let uuid = Uuid::parse_str(&id)
        .map_err(|_| RbacError::ValidationError("无效的 ID 格式".to_string()))?;

    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);

    let result = state.rbac_service.get_role_users(uuid, page, page_size).await?;
    Ok(Json(result))
}

/// 分配用户到角色
pub async fn assign_users_to_role(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<AssignUsersBody>,
) -> Result<impl IntoResponse, RbacError> {
    let role_id = Uuid::parse_str(&id)
        .map_err(|_| RbacError::ValidationError("无效的角色 ID 格式".to_string()))?;

    for user_id_str in body.user_ids {
        let user_id = Uuid::parse_str(&user_id_str)
            .map_err(|_| RbacError::ValidationError("无效的用户 ID 格式".to_string()))?;

        state.rbac_service.assign_roles_to_user(
            get_default_tenant_id(),
            user_id,
            vec![role_id],
            None,
        ).await?;
    }

    Ok(Json(serde_json::json!({ "success": true })))
}

/// 批量移除用户角色
pub async fn batch_remove_user_roles(
    State(state): State<AppState>,
    Json(body): Json<Vec<serde_json::Value>>,
) -> Result<impl IntoResponse, RbacError> {
    for item in body {
        let user_id = item.get("userId")
            .and_then(|v| v.as_str())
            .ok_or_else(|| RbacError::ValidationError("缺少 userId".to_string()))?;
        let role_id = item.get("roleId")
            .and_then(|v| v.as_str())
            .ok_or_else(|| RbacError::ValidationError("缺少 roleId".to_string()))?;

        let user_uuid = Uuid::parse_str(user_id)
            .map_err(|_| RbacError::ValidationError("无效的用户 ID".to_string()))?;
        let role_uuid = Uuid::parse_str(role_id)
            .map_err(|_| RbacError::ValidationError("无效的角色 ID".to_string()))?;

        state.rbac_service.remove_role_from_user(user_uuid, role_uuid).await?;
    }

    Ok(Json(serde_json::json!({ "success": true })))
}

/// 应用权限模板到角色
pub async fn apply_template_to_role(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<ApplyTemplateBody>,
) -> Result<impl IntoResponse, RbacError> {
    let role_id = Uuid::parse_str(&id)
        .map_err(|_| RbacError::ValidationError("无效的角色 ID 格式".to_string()))?;
    let template_id = Uuid::parse_str(&body.template_id)
        .map_err(|_| RbacError::ValidationError("无效的模板 ID 格式".to_string()))?;

    let role = state.rbac_service.apply_template_to_role(role_id, template_id, None).await?;
    Ok(Json(role))
}

// ============================================================================
// 用户路由 Handlers
// ============================================================================

/// 获取用户的角色
pub async fn get_user_roles(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, RbacError> {
    let user_id = Uuid::parse_str(&id)
        .map_err(|_| RbacError::ValidationError("无效的用户 ID 格式".to_string()))?;

    let roles = state.rbac_service.get_user_roles(get_default_tenant_id(), user_id).await?;
    Ok(Json(roles))
}

/// 移除用户角色
pub async fn remove_user_role(
    State(state): State<AppState>,
    Path((user_id, role_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, RbacError> {
    let user_uuid = Uuid::parse_str(&user_id)
        .map_err(|_| RbacError::ValidationError("无效的用户 ID 格式".to_string()))?;
    let role_uuid = Uuid::parse_str(&role_id)
        .map_err(|_| RbacError::ValidationError("无效的角色 ID 格式".to_string()))?;

    state.rbac_service.remove_role_from_user(user_uuid, role_uuid).await?;
    Ok(Json(serde_json::json!({ "success": true })))
}

/// 分配角色给用户
pub async fn assign_roles_to_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<AssignRolesBody>,
) -> Result<impl IntoResponse, RbacError> {
    let user_id = Uuid::parse_str(&id)
        .map_err(|_| RbacError::ValidationError("无效的用户 ID 格式".to_string()))?;

    let role_ids: Result<Vec<Uuid>, _> = body.role_ids.iter()
        .map(|s| Uuid::parse_str(s))
        .collect();
    let role_ids = role_ids
        .map_err(|_| RbacError::ValidationError("无效的角色 ID 格式".to_string()))?;

    state.rbac_service.assign_roles_to_user(get_default_tenant_id(), user_id, role_ids, None).await?;
    Ok(Json(serde_json::json!({ "success": true })))
}

// ============================================================================
// 权限管理 Handlers
// ============================================================================

/// 获取资源权限列表
pub async fn list_resource_permissions(
    State(state): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> Result<impl IntoResponse, RbacError> {
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);

    let result = state.rbac_service.list_resource_permissions(get_default_tenant_id(), page, page_size).await?;
    Ok(Json(result))
}

/// 授予资源权限
pub async fn grant_resource_permission(
    State(state): State<AppState>,
    Json(body): Json<GrantPermissionBody>,
) -> Result<impl IntoResponse, RbacError> {
    let resource_id = Uuid::parse_str(&body.resource_id)
        .map_err(|_| RbacError::ValidationError("无效的资源 ID 格式".to_string()))?;
    let principal_id = Uuid::parse_str(&body.principal_id)
        .map_err(|_| RbacError::ValidationError("无效的主体 ID 格式".to_string()))?;

    let permission = state.rbac_service.grant_permission(
        get_default_tenant_id(),
        body.resource_type,
        resource_id,
        body.principal_type,
        principal_id,
        body.permission,
        None,
    ).await?;

    Ok((StatusCode::CREATED, Json(permission)))
}

/// 批量授予权限
pub async fn batch_grant_permissions(
    State(state): State<AppState>,
    Json(body): Json<BatchGrantPermissionBody>,
) -> Result<impl IntoResponse, RbacError> {
    for perm in body.permissions {
        let resource_id = Uuid::parse_str(&perm.resource_id)
            .map_err(|_| RbacError::ValidationError("无效的资源 ID 格式".to_string()))?;
        let principal_id = Uuid::parse_str(&perm.principal_id)
            .map_err(|_| RbacError::ValidationError("无效的主体 ID 格式".to_string()))?;

        state.rbac_service.grant_permission(
            get_default_tenant_id(),
            perm.resource_type,
            resource_id,
            perm.principal_type,
            principal_id,
            perm.permission,
            None,
        ).await?;
    }

    Ok(Json(serde_json::json!({ "success": true })))
}

/// 获取特定资源的权限
pub async fn get_resource_permissions(
    State(state): State<AppState>,
    Path((resource_type, resource_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, RbacError> {
    let resource_uuid = Uuid::parse_str(&resource_id)
        .map_err(|_| RbacError::ValidationError("无效的资源 ID 格式".to_string()))?;

    let permissions = state.rbac_service.get_resource_permissions(
        get_default_tenant_id(),
        &resource_type,
        resource_uuid,
    ).await?;

    Ok(Json(permissions))
}

/// 撤销资源权限
pub async fn revoke_resource_permission(
    State(state): State<AppState>,
    Path((resource_type, resource_id, principal_type, principal_id)): Path<(String, String, String, String)>,
) -> Result<impl IntoResponse, RbacError> {
    let resource_uuid = Uuid::parse_str(&resource_id)
        .map_err(|_| RbacError::ValidationError("无效的资源 ID 格式".to_string()))?;
    let principal_uuid = Uuid::parse_str(&principal_id)
        .map_err(|_| RbacError::ValidationError("无效的主体 ID 格式".to_string()))?;

    state.rbac_service.revoke_permission(
        get_default_tenant_id(),
        &resource_type,
        resource_uuid,
        &principal_type,
        principal_uuid,
    ).await?;

    Ok(Json(serde_json::json!({ "success": true })))
}

/// 检查权限
pub async fn check_permission(
    State(state): State<AppState>,
    Json(body): Json<CheckPermissionBody>,
) -> Result<impl IntoResponse, RbacError> {
    // TODO: 从 JWT 获取用户 ID
    let user_id = Uuid::nil();

    let resource_id = Uuid::parse_str(&body.resource_id)
        .map_err(|_| RbacError::ValidationError("无效的资源 ID 格式".to_string()))?;

    let result = state.rbac_service.check_permission(
        get_default_tenant_id(),
        user_id,
        &body.resource_type,
        resource_id,
        &body.permission,
    ).await?;

    Ok(Json(result))
}

/// 批量检查权限
pub async fn batch_check_permissions(
    State(state): State<AppState>,
    Json(body): Json<BatchCheckPermissionBody>,
) -> Result<impl IntoResponse, RbacError> {
    // TODO: 从 JWT 获取用户 ID
    let user_id = Uuid::nil();

    let mut results = Vec::new();

    for check in body.checks {
        let resource_id = Uuid::parse_str(&check.resource_id)
            .map_err(|_| RbacError::ValidationError("无效的资源 ID 格式".to_string()))?;

        let result = state.rbac_service.check_permission(
            get_default_tenant_id(),
            user_id,
            &check.resource_type,
            resource_id,
            &check.permission,
        ).await?;

        results.push(serde_json::json!({
            "resourceType": check.resource_type,
            "resourceId": check.resource_id,
            "permission": check.permission,
            "allowed": result.allowed,
            "reason": result.reason,
        }));
    }

    Ok(Json(serde_json::json!({ "results": results })))
}

/// 获取用户对资源类型的有效权限
pub async fn get_effective_permissions(
    State(state): State<AppState>,
    Path(resource_type): Path<String>,
) -> Result<impl IntoResponse, RbacError> {
    // TODO: 从 JWT 获取用户 ID
    let user_id = Uuid::nil();

    let permissions = state.rbac_service.get_effective_permissions(
        get_default_tenant_id(),
        user_id,
        &resource_type,
    ).await?;

    Ok(Json(permissions))
}

/// 获取权限模板列表
pub async fn list_permission_templates(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, RbacError> {
    let templates = state.rbac_service.list_permission_templates().await?;
    Ok(Json(templates))
}
