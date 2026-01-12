//! 角色和权限处理器

use axum::{
    extract::Path,
    http::StatusCode,
    Json,
};
use serde::Serialize;

/// 角色响应
#[derive(Debug, Serialize)]
pub struct RoleResponse {
    pub id: String,
    pub name: String,
    pub description: String,
    pub permissions: Vec<String>,
    pub is_system: bool,
}

/// 权限响应
#[derive(Debug, Serialize)]
pub struct PermissionResponse {
    pub id: String,
    pub name: String,
    pub description: String,
    pub resource: String,
    pub action: String,
}

/// 预定义的系统角色
fn get_system_roles() -> Vec<RoleResponse> {
    vec![
        RoleResponse {
            id: "admin".to_string(),
            name: "管理员".to_string(),
            description: "完全访问权限，可以管理租户内所有资源".to_string(),
            permissions: vec![
                "tenant:*".to_string(),
                "user:*".to_string(),
                "datasource:*".to_string(),
                "dataset:*".to_string(),
                "dashboard:*".to_string(),
                "report:*".to_string(),
            ],
            is_system: true,
        },
        RoleResponse {
            id: "developer".to_string(),
            name: "开发者".to_string(),
            description: "可以创建和管理数据源、数据集、仪表板".to_string(),
            permissions: vec![
                "datasource:*".to_string(),
                "dataset:*".to_string(),
                "dashboard:*".to_string(),
                "report:*".to_string(),
            ],
            is_system: true,
        },
        RoleResponse {
            id: "analyst".to_string(),
            name: "分析师".to_string(),
            description: "可以创建仪表板和报表，但不能管理数据源".to_string(),
            permissions: vec![
                "datasource:read".to_string(),
                "dataset:read".to_string(),
                "dashboard:*".to_string(),
                "report:*".to_string(),
            ],
            is_system: true,
        },
        RoleResponse {
            id: "viewer".to_string(),
            name: "查看者".to_string(),
            description: "只能查看已共享的仪表板和报表".to_string(),
            permissions: vec![
                "dashboard:read".to_string(),
                "report:read".to_string(),
            ],
            is_system: true,
        },
    ]
}

/// 获取所有角色
pub async fn list_roles() -> Result<Json<Vec<RoleResponse>>, (StatusCode, String)> {
    // TODO: 合并系统角色和自定义角色
    Ok(Json(get_system_roles()))
}

/// 获取角色权限
pub async fn get_permissions(
    Path(id): Path<String>,
) -> Result<Json<Vec<PermissionResponse>>, (StatusCode, String)> {
    // 根据角色 ID 获取权限列表
    let permissions = match id.as_str() {
        "admin" => vec![
            PermissionResponse {
                id: "tenant:read".to_string(),
                name: "查看租户".to_string(),
                description: "查看租户信息和设置".to_string(),
                resource: "tenant".to_string(),
                action: "read".to_string(),
            },
            PermissionResponse {
                id: "tenant:write".to_string(),
                name: "编辑租户".to_string(),
                description: "修改租户信息和设置".to_string(),
                resource: "tenant".to_string(),
                action: "write".to_string(),
            },
            PermissionResponse {
                id: "user:read".to_string(),
                name: "查看用户".to_string(),
                description: "查看用户列表和详情".to_string(),
                resource: "user".to_string(),
                action: "read".to_string(),
            },
            PermissionResponse {
                id: "user:write".to_string(),
                name: "管理用户".to_string(),
                description: "创建、编辑、删除用户".to_string(),
                resource: "user".to_string(),
                action: "write".to_string(),
            },
            PermissionResponse {
                id: "datasource:read".to_string(),
                name: "查看数据源".to_string(),
                description: "查看数据源配置".to_string(),
                resource: "datasource".to_string(),
                action: "read".to_string(),
            },
            PermissionResponse {
                id: "datasource:write".to_string(),
                name: "管理数据源".to_string(),
                description: "创建、编辑、删除数据源".to_string(),
                resource: "datasource".to_string(),
                action: "write".to_string(),
            },
        ],
        "viewer" => vec![
            PermissionResponse {
                id: "dashboard:read".to_string(),
                name: "查看仪表板".to_string(),
                description: "查看共享的仪表板".to_string(),
                resource: "dashboard".to_string(),
                action: "read".to_string(),
            },
            PermissionResponse {
                id: "report:read".to_string(),
                name: "查看报表".to_string(),
                description: "查看共享的报表".to_string(),
                resource: "report".to_string(),
                action: "read".to_string(),
            },
        ],
        _ => vec![],
    };

    Ok(Json(permissions))
}
