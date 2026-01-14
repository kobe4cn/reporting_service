//! RBAC Repository 层
//!
//! 提供角色和权限的数据访问操作

use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DbErr, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use std::sync::Arc;
use uuid::Uuid;

use super::entities::{
    role, user_role, resource_permission, permission_template,
    Role, UserRole, ResourcePermission, PermissionTemplate,
};

/// RBAC Repository
pub struct RbacRepository {
    db: Arc<DatabaseConnection>,
}

impl RbacRepository {
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    // ========================================================================
    // 角色操作
    // ========================================================================

    /// 获取租户的所有角色
    pub async fn list_roles(
        &self,
        tenant_id: Uuid,
        page: u32,
        page_size: u32,
    ) -> Result<(Vec<Role>, u64), DbErr> {
        let paginator = role::Entity::find()
            .filter(role::Column::TenantId.eq(tenant_id))
            .order_by_asc(role::Column::Name)
            .paginate(self.db.as_ref(), page_size as u64);

        let total = paginator.num_items().await?;
        let roles = paginator.fetch_page((page - 1) as u64).await?;

        Ok((roles, total))
    }

    /// 根据 ID 获取角色
    pub async fn get_role(&self, id: Uuid) -> Result<Option<Role>, DbErr> {
        role::Entity::find_by_id(id)
            .one(self.db.as_ref())
            .await
    }

    /// 根据名称获取角色
    pub async fn get_role_by_name(&self, tenant_id: Uuid, name: &str) -> Result<Option<Role>, DbErr> {
        role::Entity::find()
            .filter(role::Column::TenantId.eq(tenant_id))
            .filter(role::Column::Name.eq(name))
            .one(self.db.as_ref())
            .await
    }

    /// 创建角色
    pub async fn create_role(&self, role: role::ActiveModel) -> Result<Role, DbErr> {
        role.insert(self.db.as_ref()).await
    }

    /// 更新角色
    pub async fn update_role(&self, role: role::ActiveModel) -> Result<Role, DbErr> {
        role.update(self.db.as_ref()).await
    }

    /// 删除角色
    pub async fn delete_role(&self, id: Uuid) -> Result<u64, DbErr> {
        let result = role::Entity::delete_by_id(id)
            .exec(self.db.as_ref())
            .await?;
        Ok(result.rows_affected)
    }

    /// 获取角色的用户数量
    pub async fn get_role_user_count(&self, role_id: Uuid) -> Result<u64, DbErr> {
        user_role::Entity::find()
            .filter(user_role::Column::RoleId.eq(role_id))
            .count(self.db.as_ref())
            .await
    }

    // ========================================================================
    // 用户角色操作
    // ========================================================================

    /// 获取用户的角色
    pub async fn get_user_roles(&self, tenant_id: Uuid, user_id: Uuid) -> Result<Vec<Role>, DbErr> {
        let user_roles = user_role::Entity::find()
            .filter(user_role::Column::TenantId.eq(tenant_id))
            .filter(user_role::Column::UserId.eq(user_id))
            .all(self.db.as_ref())
            .await?;

        let role_ids: Vec<Uuid> = user_roles.iter().map(|ur| ur.role_id).collect();

        if role_ids.is_empty() {
            return Ok(vec![]);
        }

        role::Entity::find()
            .filter(role::Column::Id.is_in(role_ids))
            .all(self.db.as_ref())
            .await
    }

    /// 获取角色的用户列表
    pub async fn get_role_users(
        &self,
        role_id: Uuid,
        page: u32,
        page_size: u32,
    ) -> Result<(Vec<UserRole>, u64), DbErr> {
        let paginator = user_role::Entity::find()
            .filter(user_role::Column::RoleId.eq(role_id))
            .order_by_desc(user_role::Column::AssignedAt)
            .paginate(self.db.as_ref(), page_size as u64);

        let total = paginator.num_items().await?;
        let user_roles = paginator.fetch_page((page - 1) as u64).await?;

        Ok((user_roles, total))
    }

    /// 分配角色给用户
    pub async fn assign_role(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        role_id: Uuid,
        assigned_by: Option<Uuid>,
    ) -> Result<UserRole, DbErr> {
        let user_role = user_role::ActiveModel {
            id: Set(Uuid::new_v4()),
            tenant_id: Set(tenant_id),
            user_id: Set(user_id),
            role_id: Set(role_id),
            assigned_at: Set(chrono::Utc::now()),
            assigned_by: Set(assigned_by),
            expires_at: Set(None),
        };

        user_role.insert(self.db.as_ref()).await
    }

    /// 移除用户角色
    pub async fn remove_user_role(&self, user_id: Uuid, role_id: Uuid) -> Result<u64, DbErr> {
        let result = user_role::Entity::delete_many()
            .filter(user_role::Column::UserId.eq(user_id))
            .filter(user_role::Column::RoleId.eq(role_id))
            .exec(self.db.as_ref())
            .await?;
        Ok(result.rows_affected)
    }

    /// 获取所有角色分配
    pub async fn list_role_assignments(
        &self,
        tenant_id: Uuid,
        page: u32,
        page_size: u32,
    ) -> Result<(Vec<UserRole>, u64), DbErr> {
        let paginator = user_role::Entity::find()
            .filter(user_role::Column::TenantId.eq(tenant_id))
            .order_by_desc(user_role::Column::AssignedAt)
            .paginate(self.db.as_ref(), page_size as u64);

        let total = paginator.num_items().await?;
        let assignments = paginator.fetch_page((page - 1) as u64).await?;

        Ok((assignments, total))
    }

    // ========================================================================
    // 资源权限操作
    // ========================================================================

    /// 获取资源的权限列表
    pub async fn get_resource_permissions(
        &self,
        tenant_id: Uuid,
        resource_type: &str,
        resource_id: Uuid,
    ) -> Result<Vec<ResourcePermission>, DbErr> {
        resource_permission::Entity::find()
            .filter(resource_permission::Column::TenantId.eq(tenant_id))
            .filter(resource_permission::Column::ResourceType.eq(resource_type))
            .filter(resource_permission::Column::ResourceId.eq(resource_id))
            .all(self.db.as_ref())
            .await
    }

    /// 获取所有资源权限（分页）
    pub async fn list_resource_permissions(
        &self,
        tenant_id: Uuid,
        page: u32,
        page_size: u32,
    ) -> Result<(Vec<ResourcePermission>, u64), DbErr> {
        let paginator = resource_permission::Entity::find()
            .filter(resource_permission::Column::TenantId.eq(tenant_id))
            .order_by_desc(resource_permission::Column::GrantedAt)
            .paginate(self.db.as_ref(), page_size as u64);

        let total = paginator.num_items().await?;
        let permissions = paginator.fetch_page((page - 1) as u64).await?;

        Ok((permissions, total))
    }

    /// 授予资源权限
    pub async fn grant_permission(
        &self,
        permission: resource_permission::ActiveModel,
    ) -> Result<ResourcePermission, DbErr> {
        permission.insert(self.db.as_ref()).await
    }

    /// 撤销资源权限
    pub async fn revoke_permission(
        &self,
        tenant_id: Uuid,
        resource_type: &str,
        resource_id: Uuid,
        principal_type: &str,
        principal_id: Uuid,
    ) -> Result<u64, DbErr> {
        let result = resource_permission::Entity::delete_many()
            .filter(resource_permission::Column::TenantId.eq(tenant_id))
            .filter(resource_permission::Column::ResourceType.eq(resource_type))
            .filter(resource_permission::Column::ResourceId.eq(resource_id))
            .filter(resource_permission::Column::PrincipalType.eq(principal_type))
            .filter(resource_permission::Column::PrincipalId.eq(principal_id))
            .exec(self.db.as_ref())
            .await?;
        Ok(result.rows_affected)
    }

    /// 检查用户是否有特定权限
    pub async fn check_permission(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        resource_type: &str,
        resource_id: Uuid,
        permission: &str,
    ) -> Result<bool, DbErr> {
        // 检查直接用户权限
        let direct = resource_permission::Entity::find()
            .filter(resource_permission::Column::TenantId.eq(tenant_id))
            .filter(resource_permission::Column::ResourceType.eq(resource_type))
            .filter(resource_permission::Column::ResourceId.eq(resource_id))
            .filter(resource_permission::Column::PrincipalType.eq("user"))
            .filter(resource_permission::Column::PrincipalId.eq(user_id))
            .filter(resource_permission::Column::Permission.eq(permission))
            .one(self.db.as_ref())
            .await?;

        if direct.is_some() {
            return Ok(true);
        }

        // 检查角色权限
        let user_roles = self.get_user_roles(tenant_id, user_id).await?;
        for role in user_roles {
            let role_permission = resource_permission::Entity::find()
                .filter(resource_permission::Column::TenantId.eq(tenant_id))
                .filter(resource_permission::Column::ResourceType.eq(resource_type))
                .filter(resource_permission::Column::ResourceId.eq(resource_id))
                .filter(resource_permission::Column::PrincipalType.eq("role"))
                .filter(resource_permission::Column::PrincipalId.eq(role.id))
                .filter(resource_permission::Column::Permission.eq(permission))
                .one(self.db.as_ref())
                .await?;

            if role_permission.is_some() {
                return Ok(true);
            }
        }

        Ok(false)
    }

    // ========================================================================
    // 权限模板操作
    // ========================================================================

    /// 获取权限模板列表
    pub async fn list_permission_templates(&self) -> Result<Vec<PermissionTemplate>, DbErr> {
        permission_template::Entity::find()
            .order_by_asc(permission_template::Column::Name)
            .all(self.db.as_ref())
            .await
    }

    /// 获取权限模板
    pub async fn get_permission_template(&self, id: Uuid) -> Result<Option<PermissionTemplate>, DbErr> {
        permission_template::Entity::find_by_id(id)
            .one(self.db.as_ref())
            .await
    }
}
