//! RBAC Service 层
//!
//! 提供角色和权限管理的业务逻辑

use sea_orm::Set;
use std::sync::Arc;
use thiserror::Error;
use uuid::Uuid;

use super::entities::{role, resource_permission, Role, UserRole, ResourcePermission, PermissionTemplate};
use super::repository::RbacRepository;

/// RBAC 服务错误
#[derive(Debug, Error)]
pub enum RbacError {
    #[error("角色不存在: {0}")]
    RoleNotFound(String),
    #[error("角色名称已存在: {0}")]
    RoleNameExists(String),
    #[error("无法删除系统角色")]
    CannotDeleteSystemRole,
    #[error("权限模板不存在: {0}")]
    TemplateNotFound(String),
    #[error("数据库错误: {0}")]
    DatabaseError(#[from] sea_orm::DbErr),
    #[error("验证错误: {0}")]
    ValidationError(String),
}

/// 创建角色请求
#[derive(Debug)]
pub struct CreateRoleRequest {
    pub name: String,
    pub description: Option<String>,
    pub permissions: Vec<String>,
}

/// 更新角色请求
#[derive(Debug)]
pub struct UpdateRoleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub permissions: Option<Vec<String>>,
}

/// 角色响应（带用户数量）
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub is_system: bool,
    pub is_default: bool,
    pub permissions: Vec<String>,
    pub user_count: u64,
    pub created_at: String,
    pub updated_at: String,
}

/// 分页响应
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

/// RBAC 服务
pub struct RbacService {
    repository: Arc<RbacRepository>,
}

impl RbacService {
    pub fn new(repository: Arc<RbacRepository>) -> Self {
        Self { repository }
    }

    // ========================================================================
    // 角色管理
    // ========================================================================

    /// 获取角色列表
    pub async fn list_roles(
        &self,
        tenant_id: Uuid,
        page: u32,
        page_size: u32,
    ) -> Result<PageResponse<RoleResponse>, RbacError> {
        let (roles, total) = self.repository.list_roles(tenant_id, page, page_size).await?;

        let mut items = Vec::new();
        for role in roles {
            let user_count = self.repository.get_role_user_count(role.id).await?;
            items.push(self.role_to_response(role, user_count));
        }

        let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;

        Ok(PageResponse {
            items,
            total,
            page,
            page_size,
            total_pages,
        })
    }

    /// 获取单个角色
    pub async fn get_role(&self, id: Uuid) -> Result<RoleResponse, RbacError> {
        let role = self.repository.get_role(id).await?
            .ok_or_else(|| RbacError::RoleNotFound(id.to_string()))?;

        let user_count = self.repository.get_role_user_count(role.id).await?;
        Ok(self.role_to_response(role, user_count))
    }

    /// 创建角色
    pub async fn create_role(
        &self,
        tenant_id: Uuid,
        request: CreateRoleRequest,
        created_by: Option<Uuid>,
    ) -> Result<RoleResponse, RbacError> {
        // 检查名称是否已存在
        if let Some(_) = self.repository.get_role_by_name(tenant_id, &request.name).await? {
            return Err(RbacError::RoleNameExists(request.name));
        }

        let now = chrono::Utc::now();
        let role = role::ActiveModel {
            id: Set(Uuid::new_v4()),
            tenant_id: Set(tenant_id),
            name: Set(request.name),
            description: Set(request.description),
            is_system: Set(false),
            is_default: Set(false),
            permissions: Set(serde_json::json!(request.permissions)),
            metadata: Set(serde_json::json!({})),
            created_at: Set(now),
            updated_at: Set(now),
            created_by: Set(created_by),
            updated_by: Set(None),
        };

        let created = self.repository.create_role(role).await?;
        Ok(self.role_to_response(created, 0))
    }

    /// 更新角色
    pub async fn update_role(
        &self,
        id: Uuid,
        request: UpdateRoleRequest,
        updated_by: Option<Uuid>,
    ) -> Result<RoleResponse, RbacError> {
        let existing = self.repository.get_role(id).await?
            .ok_or_else(|| RbacError::RoleNotFound(id.to_string()))?;

        // 检查是否是系统角色（系统角色只能修改描述）
        if existing.is_system {
            if request.name.is_some() || request.permissions.is_some() {
                return Err(RbacError::ValidationError(
                    "系统角色只能修改描述".to_string()
                ));
            }
        }

        // 如果修改名称，检查是否冲突
        if let Some(ref name) = request.name {
            if let Some(other) = self.repository.get_role_by_name(existing.tenant_id, name).await? {
                if other.id != id {
                    return Err(RbacError::RoleNameExists(name.clone()));
                }
            }
        }

        let mut role: role::ActiveModel = existing.into();

        if let Some(name) = request.name {
            role.name = Set(name);
        }
        if let Some(description) = request.description {
            role.description = Set(Some(description));
        }
        if let Some(permissions) = request.permissions {
            role.permissions = Set(serde_json::json!(permissions));
        }
        role.updated_at = Set(chrono::Utc::now());
        role.updated_by = Set(updated_by);

        let updated = self.repository.update_role(role).await?;
        let user_count = self.repository.get_role_user_count(updated.id).await?;
        Ok(self.role_to_response(updated, user_count))
    }

    /// 删除角色
    pub async fn delete_role(&self, id: Uuid) -> Result<(), RbacError> {
        let role = self.repository.get_role(id).await?
            .ok_or_else(|| RbacError::RoleNotFound(id.to_string()))?;

        if role.is_system {
            return Err(RbacError::CannotDeleteSystemRole);
        }

        self.repository.delete_role(id).await?;
        Ok(())
    }

    /// 复制角色
    pub async fn duplicate_role(
        &self,
        id: Uuid,
        created_by: Option<Uuid>,
    ) -> Result<RoleResponse, RbacError> {
        let original = self.repository.get_role(id).await?
            .ok_or_else(|| RbacError::RoleNotFound(id.to_string()))?;

        let new_name = format!("{} (副本)", original.name);

        let now = chrono::Utc::now();
        let role = role::ActiveModel {
            id: Set(Uuid::new_v4()),
            tenant_id: Set(original.tenant_id),
            name: Set(new_name),
            description: Set(original.description),
            is_system: Set(false),
            is_default: Set(false),
            permissions: Set(original.permissions),
            metadata: Set(original.metadata),
            created_at: Set(now),
            updated_at: Set(now),
            created_by: Set(created_by),
            updated_by: Set(None),
        };

        let created = self.repository.create_role(role).await?;
        Ok(self.role_to_response(created, 0))
    }

    // ========================================================================
    // 用户角色分配
    // ========================================================================

    /// 获取用户的角色
    pub async fn get_user_roles(&self, tenant_id: Uuid, user_id: Uuid) -> Result<Vec<RoleResponse>, RbacError> {
        let roles = self.repository.get_user_roles(tenant_id, user_id).await?;

        let mut responses = Vec::new();
        for role in roles {
            let user_count = self.repository.get_role_user_count(role.id).await?;
            responses.push(self.role_to_response(role, user_count));
        }

        Ok(responses)
    }

    /// 获取角色的用户列表
    pub async fn get_role_users(
        &self,
        role_id: Uuid,
        page: u32,
        page_size: u32,
    ) -> Result<PageResponse<UserRoleResponse>, RbacError> {
        let (user_roles, total) = self.repository.get_role_users(role_id, page, page_size).await?;

        let items: Vec<UserRoleResponse> = user_roles.into_iter().map(|ur| UserRoleResponse {
            id: ur.id.to_string(),
            user_id: ur.user_id.to_string(),
            role_id: ur.role_id.to_string(),
            assigned_at: ur.assigned_at.to_rfc3339(),
            assigned_by: ur.assigned_by.map(|id| id.to_string()),
        }).collect();

        let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;

        Ok(PageResponse {
            items,
            total,
            page,
            page_size,
            total_pages,
        })
    }

    /// 分配角色给用户
    pub async fn assign_roles_to_user(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        role_ids: Vec<Uuid>,
        assigned_by: Option<Uuid>,
    ) -> Result<(), RbacError> {
        for role_id in role_ids {
            // 检查角色是否存在
            self.repository.get_role(role_id).await?
                .ok_or_else(|| RbacError::RoleNotFound(role_id.to_string()))?;

            // 分配角色（忽略已存在的）
            let _ = self.repository.assign_role(tenant_id, user_id, role_id, assigned_by).await;
        }
        Ok(())
    }

    /// 从用户移除角色
    pub async fn remove_role_from_user(
        &self,
        user_id: Uuid,
        role_id: Uuid,
    ) -> Result<(), RbacError> {
        self.repository.remove_user_role(user_id, role_id).await?;
        Ok(())
    }

    /// 获取角色分配列表
    pub async fn list_role_assignments(
        &self,
        tenant_id: Uuid,
        page: u32,
        page_size: u32,
    ) -> Result<PageResponse<UserRoleResponse>, RbacError> {
        let (assignments, total) = self.repository.list_role_assignments(tenant_id, page, page_size).await?;

        let items: Vec<UserRoleResponse> = assignments.into_iter().map(|ur| UserRoleResponse {
            id: ur.id.to_string(),
            user_id: ur.user_id.to_string(),
            role_id: ur.role_id.to_string(),
            assigned_at: ur.assigned_at.to_rfc3339(),
            assigned_by: ur.assigned_by.map(|id| id.to_string()),
        }).collect();

        let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;

        Ok(PageResponse {
            items,
            total,
            page,
            page_size,
            total_pages,
        })
    }

    // ========================================================================
    // 资源权限管理
    // ========================================================================

    /// 获取资源权限
    pub async fn get_resource_permissions(
        &self,
        tenant_id: Uuid,
        resource_type: &str,
        resource_id: Uuid,
    ) -> Result<Vec<ResourcePermissionResponse>, RbacError> {
        let permissions = self.repository.get_resource_permissions(tenant_id, resource_type, resource_id).await?;

        Ok(permissions.into_iter().map(|p| ResourcePermissionResponse {
            id: p.id.to_string(),
            resource_type: p.resource_type,
            resource_id: p.resource_id.to_string(),
            principal_type: p.principal_type,
            principal_id: p.principal_id.to_string(),
            permission: p.permission,
            granted_at: p.granted_at.to_rfc3339(),
        }).collect())
    }

    /// 列出所有资源权限
    pub async fn list_resource_permissions(
        &self,
        tenant_id: Uuid,
        page: u32,
        page_size: u32,
    ) -> Result<PageResponse<ResourcePermissionResponse>, RbacError> {
        let (permissions, total) = self.repository.list_resource_permissions(tenant_id, page, page_size).await?;

        let items: Vec<ResourcePermissionResponse> = permissions.into_iter().map(|p| ResourcePermissionResponse {
            id: p.id.to_string(),
            resource_type: p.resource_type,
            resource_id: p.resource_id.to_string(),
            principal_type: p.principal_type,
            principal_id: p.principal_id.to_string(),
            permission: p.permission,
            granted_at: p.granted_at.to_rfc3339(),
        }).collect();

        let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;

        Ok(PageResponse {
            items,
            total,
            page,
            page_size,
            total_pages,
        })
    }

    /// 授予资源权限
    pub async fn grant_permission(
        &self,
        tenant_id: Uuid,
        resource_type: String,
        resource_id: Uuid,
        principal_type: String,
        principal_id: Uuid,
        permission: String,
        granted_by: Option<Uuid>,
    ) -> Result<ResourcePermissionResponse, RbacError> {
        let perm = resource_permission::ActiveModel {
            id: Set(Uuid::new_v4()),
            tenant_id: Set(tenant_id),
            resource_type: Set(resource_type),
            resource_id: Set(resource_id),
            principal_type: Set(principal_type),
            principal_id: Set(principal_id),
            permission: Set(permission),
            granted_at: Set(chrono::Utc::now()),
            granted_by: Set(granted_by),
            expires_at: Set(None),
        };

        let created = self.repository.grant_permission(perm).await?;

        Ok(ResourcePermissionResponse {
            id: created.id.to_string(),
            resource_type: created.resource_type,
            resource_id: created.resource_id.to_string(),
            principal_type: created.principal_type,
            principal_id: created.principal_id.to_string(),
            permission: created.permission,
            granted_at: created.granted_at.to_rfc3339(),
        })
    }

    /// 撤销资源权限
    pub async fn revoke_permission(
        &self,
        tenant_id: Uuid,
        resource_type: &str,
        resource_id: Uuid,
        principal_type: &str,
        principal_id: Uuid,
    ) -> Result<(), RbacError> {
        self.repository.revoke_permission(tenant_id, resource_type, resource_id, principal_type, principal_id).await?;
        Ok(())
    }

    /// 检查权限
    pub async fn check_permission(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        resource_type: &str,
        resource_id: Uuid,
        permission: &str,
    ) -> Result<PermissionCheckResponse, RbacError> {
        let allowed = self.repository.check_permission(tenant_id, user_id, resource_type, resource_id, permission).await?;

        Ok(PermissionCheckResponse {
            allowed,
            reason: if allowed { "权限已授予".to_string() } else { "无此权限".to_string() },
        })
    }

    /// 获取用户对某类型资源的有效权限
    pub async fn get_effective_permissions(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        resource_type: &str,
    ) -> Result<Vec<String>, RbacError> {
        // 获取用户角色
        let roles = self.repository.get_user_roles(tenant_id, user_id).await?;

        let mut permissions = std::collections::HashSet::new();

        // 从角色权限中提取
        for role in roles {
            if let Some(perms) = role.permissions.as_array() {
                for perm in perms {
                    if let Some(p) = perm.as_str() {
                        if p == "*" || p.starts_with(&format!("{}:", resource_type)) || p.starts_with("read:") || p.starts_with("write:") {
                            permissions.insert(p.to_string());
                        }
                    }
                }
            }
        }

        Ok(permissions.into_iter().collect())
    }

    // ========================================================================
    // 权限模板
    // ========================================================================

    /// 获取权限模板列表
    pub async fn list_permission_templates(&self) -> Result<Vec<PermissionTemplateResponse>, RbacError> {
        let templates = self.repository.list_permission_templates().await?;

        Ok(templates.into_iter().map(|t| PermissionTemplateResponse {
            id: t.id.to_string(),
            name: t.name,
            description: t.description,
            is_system: t.is_system,
            permissions: t.permissions,
        }).collect())
    }

    /// 应用权限模板到角色
    pub async fn apply_template_to_role(
        &self,
        role_id: Uuid,
        template_id: Uuid,
        updated_by: Option<Uuid>,
    ) -> Result<RoleResponse, RbacError> {
        let role = self.repository.get_role(role_id).await?
            .ok_or_else(|| RbacError::RoleNotFound(role_id.to_string()))?;

        if role.is_system {
            return Err(RbacError::ValidationError("无法修改系统角色".to_string()));
        }

        let template = self.repository.get_permission_template(template_id).await?
            .ok_or_else(|| RbacError::TemplateNotFound(template_id.to_string()))?;

        let mut role_model: role::ActiveModel = role.into();
        role_model.permissions = Set(template.permissions);
        role_model.updated_at = Set(chrono::Utc::now());
        role_model.updated_by = Set(updated_by);

        let updated = self.repository.update_role(role_model).await?;
        let user_count = self.repository.get_role_user_count(updated.id).await?;
        Ok(self.role_to_response(updated, user_count))
    }

    // ========================================================================
    // 辅助方法
    // ========================================================================

    fn role_to_response(&self, role: Role, user_count: u64) -> RoleResponse {
        let permissions: Vec<String> = role.permissions
            .as_array()
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();

        RoleResponse {
            id: role.id.to_string(),
            name: role.name,
            description: role.description,
            is_system: role.is_system,
            is_default: role.is_default,
            permissions,
            user_count,
            created_at: role.created_at.to_rfc3339(),
            updated_at: role.updated_at.to_rfc3339(),
        }
    }
}

/// 用户角色响应
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserRoleResponse {
    pub id: String,
    pub user_id: String,
    pub role_id: String,
    pub assigned_at: String,
    pub assigned_by: Option<String>,
}

/// 资源权限响应
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourcePermissionResponse {
    pub id: String,
    pub resource_type: String,
    pub resource_id: String,
    pub principal_type: String,
    pub principal_id: String,
    pub permission: String,
    pub granted_at: String,
}

/// 权限检查响应
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionCheckResponse {
    pub allowed: bool,
    pub reason: String,
}

/// 权限模板响应
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionTemplateResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub is_system: bool,
    pub permissions: serde_json::Value,
}
