//! 权限枚举

use serde::{Deserialize, Serialize};

/// 资源类型
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceType {
    Tenant,
    Workspace,
    DataSource,
    Dataset,
    Dashboard,
    Report,
    User,
    Role,
    ApiKey,
}

/// 操作类型
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionType {
    View,
    Create,
    Edit,
    Delete,
    Share,
    Export,
    Execute,
    Admin,
}

/// 权限
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permission {
    pub resource_type: ResourceType,
    pub resource_id: Option<String>,
    pub action: ActionType,
}

impl Permission {
    pub fn new(resource_type: ResourceType, action: ActionType) -> Self {
        Self {
            resource_type,
            resource_id: None,
            action,
        }
    }

    pub fn with_resource(resource_type: ResourceType, resource_id: String, action: ActionType) -> Self {
        Self {
            resource_type,
            resource_id: Some(resource_id),
            action,
        }
    }
}

/// 预定义角色权限
pub mod role_permissions {
    use super::*;

    /// 获取管理员权限
    pub fn admin_permissions() -> Vec<Permission> {
        vec![
            Permission::new(ResourceType::Tenant, ActionType::Admin),
            Permission::new(ResourceType::Workspace, ActionType::Admin),
            Permission::new(ResourceType::DataSource, ActionType::Admin),
            Permission::new(ResourceType::Dataset, ActionType::Admin),
            Permission::new(ResourceType::Dashboard, ActionType::Admin),
            Permission::new(ResourceType::Report, ActionType::Admin),
            Permission::new(ResourceType::User, ActionType::Admin),
            Permission::new(ResourceType::Role, ActionType::Admin),
        ]
    }

    /// 获取开发者权限
    pub fn developer_permissions() -> Vec<Permission> {
        vec![
            Permission::new(ResourceType::DataSource, ActionType::View),
            Permission::new(ResourceType::DataSource, ActionType::Create),
            Permission::new(ResourceType::DataSource, ActionType::Edit),
            Permission::new(ResourceType::Dataset, ActionType::View),
            Permission::new(ResourceType::Dataset, ActionType::Create),
            Permission::new(ResourceType::Dataset, ActionType::Edit),
            Permission::new(ResourceType::Dataset, ActionType::Delete),
            Permission::new(ResourceType::Dashboard, ActionType::View),
            Permission::new(ResourceType::Dashboard, ActionType::Create),
            Permission::new(ResourceType::Dashboard, ActionType::Edit),
            Permission::new(ResourceType::Dashboard, ActionType::Delete),
            Permission::new(ResourceType::Dashboard, ActionType::Share),
            Permission::new(ResourceType::Report, ActionType::View),
            Permission::new(ResourceType::Report, ActionType::Create),
            Permission::new(ResourceType::Report, ActionType::Edit),
            Permission::new(ResourceType::Report, ActionType::Delete),
        ]
    }

    /// 获取分析师权限
    pub fn analyst_permissions() -> Vec<Permission> {
        vec![
            Permission::new(ResourceType::DataSource, ActionType::View),
            Permission::new(ResourceType::Dataset, ActionType::View),
            Permission::new(ResourceType::Dataset, ActionType::Execute),
            Permission::new(ResourceType::Dashboard, ActionType::View),
            Permission::new(ResourceType::Dashboard, ActionType::Create),
            Permission::new(ResourceType::Dashboard, ActionType::Edit),
            Permission::new(ResourceType::Report, ActionType::View),
            Permission::new(ResourceType::Report, ActionType::Export),
        ]
    }

    /// 获取查看者权限
    pub fn viewer_permissions() -> Vec<Permission> {
        vec![
            Permission::new(ResourceType::Dashboard, ActionType::View),
            Permission::new(ResourceType::Report, ActionType::View),
            Permission::new(ResourceType::Report, ActionType::Export),
        ]
    }
}
