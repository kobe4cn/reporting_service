//! RBAC 实体定义

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// 角色实体
pub mod role {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "roles", schema_name = "rbac")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: Uuid,
        pub tenant_id: Uuid,
        pub name: String,
        pub description: Option<String>,
        pub is_system: bool,
        pub is_default: bool,
        #[sea_orm(column_type = "Json")]
        pub permissions: Json,
        #[sea_orm(column_type = "Json")]
        pub metadata: Json,
        pub created_at: DateTime<Utc>,
        pub updated_at: DateTime<Utc>,
        pub created_by: Option<Uuid>,
        pub updated_by: Option<Uuid>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(has_many = "super::user_role::Entity")]
        UserRoles,
    }

    impl Related<super::user_role::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::UserRoles.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}

/// 用户角色关联实体
pub mod user_role {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "user_roles", schema_name = "rbac")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: Uuid,
        pub tenant_id: Uuid,
        pub user_id: Uuid,
        pub role_id: Uuid,
        pub assigned_at: DateTime<Utc>,
        pub assigned_by: Option<Uuid>,
        pub expires_at: Option<DateTime<Utc>>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(
            belongs_to = "super::role::Entity",
            from = "Column::RoleId",
            to = "super::role::Column::Id"
        )]
        Role,
    }

    impl Related<super::role::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Role.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}

/// 资源权限实体
pub mod resource_permission {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "resource_permissions", schema_name = "rbac")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: Uuid,
        pub tenant_id: Uuid,
        pub resource_type: String,
        pub resource_id: Uuid,
        pub principal_type: String,
        pub principal_id: Uuid,
        pub permission: String,
        pub granted_at: DateTime<Utc>,
        pub granted_by: Option<Uuid>,
        pub expires_at: Option<DateTime<Utc>>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// 权限模板实体
pub mod permission_template {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "permission_templates", schema_name = "rbac")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: Uuid,
        pub tenant_id: Option<Uuid>,
        pub name: String,
        pub description: Option<String>,
        pub is_system: bool,
        #[sea_orm(column_type = "Json")]
        pub permissions: Json,
        pub created_at: DateTime<Utc>,
        pub updated_at: DateTime<Utc>,
        pub created_by: Option<Uuid>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

// 类型别名
pub type Role = role::Model;
pub type RoleEntity = role::Entity;
pub type RoleActiveModel = role::ActiveModel;

pub type UserRole = user_role::Model;
pub type UserRoleEntity = user_role::Entity;
pub type UserRoleActiveModel = user_role::ActiveModel;

pub type ResourcePermission = resource_permission::Model;
pub type ResourcePermissionEntity = resource_permission::Entity;
pub type ResourcePermissionActiveModel = resource_permission::ActiveModel;

pub type PermissionTemplate = permission_template::Model;
pub type PermissionTemplateEntity = permission_template::Entity;
pub type PermissionTemplateActiveModel = permission_template::ActiveModel;
