//! 数据访问层
//!
//! 提供仪表板的持久化存储接口

use std::collections::HashMap;
use std::sync::RwLock;

use crate::dashboards::Dashboard;

/// 仓储错误
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("存储错误: {0}")]
    StorageError(String),
    #[error("序列化错误: {0}")]
    SerializationError(String),
    #[error("未找到: {0}")]
    NotFound(String),
}

/// 仪表板仓储
pub struct DashboardRepository {
    /// 内存存储（开发用）
    storage: RwLock<HashMap<String, Dashboard>>,
}

impl DashboardRepository {
    /// 创建仓储
    pub fn new() -> Self {
        Self {
            storage: RwLock::new(HashMap::new()),
        }
    }

    /// 保存仪表板
    pub async fn save(&self, dashboard: &Dashboard) -> Result<(), RepositoryError> {
        let mut storage = self
            .storage
            .write()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        storage.insert(dashboard.id.clone(), dashboard.clone());
        Ok(())
    }

    /// 根据 ID 查找仪表板
    pub async fn find_by_id(&self, id: &str) -> Result<Option<Dashboard>, RepositoryError> {
        let storage = self
            .storage
            .read()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        Ok(storage.get(id).cloned())
    }

    /// 查找所有仪表板
    pub async fn find_all(
        &self,
        tenant_id: &str,
        folder_id: Option<&str>,
        search: Option<&str>,
        page: u32,
        page_size: u32,
    ) -> Result<(Vec<Dashboard>, u64), RepositoryError> {
        let storage = self
            .storage
            .read()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        let mut dashboards: Vec<Dashboard> = storage
            .values()
            .filter(|d| d.tenant_id == tenant_id)
            .filter(|d| {
                folder_id
                    .map(|fid| d.folder_id.as_deref() == Some(fid))
                    .unwrap_or(true)
            })
            .filter(|d| {
                search
                    .map(|s| {
                        d.name.to_lowercase().contains(&s.to_lowercase())
                            || d.description
                                .as_ref()
                                .map(|desc| desc.to_lowercase().contains(&s.to_lowercase()))
                                .unwrap_or(false)
                    })
                    .unwrap_or(true)
            })
            .cloned()
            .collect();

        // 按更新时间排序
        dashboards.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

        let total = dashboards.len() as u64;

        // 分页
        let start = ((page - 1) * page_size) as usize;
        let end = (start + page_size as usize).min(dashboards.len());

        let paged = if start < dashboards.len() {
            dashboards[start..end].to_vec()
        } else {
            vec![]
        };

        Ok((paged, total))
    }

    /// 删除仪表板
    pub async fn delete(&self, id: &str) -> Result<bool, RepositoryError> {
        let mut storage = self
            .storage
            .write()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        Ok(storage.remove(id).is_some())
    }

    /// 根据文件夹 ID 查找仪表板
    pub async fn find_by_folder(
        &self,
        tenant_id: &str,
        folder_id: &str,
    ) -> Result<Vec<Dashboard>, RepositoryError> {
        let storage = self
            .storage
            .read()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        let dashboards: Vec<Dashboard> = storage
            .values()
            .filter(|d| d.tenant_id == tenant_id && d.folder_id.as_deref() == Some(folder_id))
            .cloned()
            .collect();

        Ok(dashboards)
    }

    /// 查找已发布的仪表板
    pub async fn find_published(&self, tenant_id: &str) -> Result<Vec<Dashboard>, RepositoryError> {
        let storage = self
            .storage
            .read()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        let dashboards: Vec<Dashboard> = storage
            .values()
            .filter(|d| d.tenant_id == tenant_id && d.is_published)
            .cloned()
            .collect();

        Ok(dashboards)
    }

    /// 查找用户创建的仪表板
    pub async fn find_by_creator(
        &self,
        tenant_id: &str,
        user_id: &str,
    ) -> Result<Vec<Dashboard>, RepositoryError> {
        let storage = self
            .storage
            .read()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        let dashboards: Vec<Dashboard> = storage
            .values()
            .filter(|d| d.tenant_id == tenant_id && d.created_by == user_id)
            .cloned()
            .collect();

        Ok(dashboards)
    }

    /// 统计仪表板数量
    pub async fn count(&self, tenant_id: &str) -> Result<u64, RepositoryError> {
        let storage = self
            .storage
            .read()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        let count = storage
            .values()
            .filter(|d| d.tenant_id == tenant_id)
            .count();

        Ok(count as u64)
    }

    /// 检查名称是否存在
    pub async fn name_exists(
        &self,
        tenant_id: &str,
        name: &str,
        exclude_id: Option<&str>,
    ) -> Result<bool, RepositoryError> {
        let storage = self
            .storage
            .read()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        let exists = storage.values().any(|d| {
            d.tenant_id == tenant_id
                && d.name.to_lowercase() == name.to_lowercase()
                && exclude_id.map(|eid| d.id != eid).unwrap_or(true)
        });

        Ok(exists)
    }
}

impl Default for DashboardRepository {
    fn default() -> Self {
        Self::new()
    }
}

/// 文件夹仓储
pub struct FolderRepository {
    storage: RwLock<HashMap<String, Folder>>,
}

/// 文件夹
#[derive(Debug, Clone)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub tenant_id: String,
    pub created_by: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl FolderRepository {
    pub fn new() -> Self {
        Self {
            storage: RwLock::new(HashMap::new()),
        }
    }

    pub async fn save(&self, folder: &Folder) -> Result<(), RepositoryError> {
        let mut storage = self
            .storage
            .write()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        storage.insert(folder.id.clone(), folder.clone());
        Ok(())
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Folder>, RepositoryError> {
        let storage = self
            .storage
            .read()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        Ok(storage.get(id).cloned())
    }

    pub async fn find_by_parent(
        &self,
        tenant_id: &str,
        parent_id: Option<&str>,
    ) -> Result<Vec<Folder>, RepositoryError> {
        let storage = self
            .storage
            .read()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        let folders: Vec<Folder> = storage
            .values()
            .filter(|f| f.tenant_id == tenant_id && f.parent_id.as_deref() == parent_id)
            .cloned()
            .collect();

        Ok(folders)
    }

    pub async fn delete(&self, id: &str) -> Result<bool, RepositoryError> {
        let mut storage = self
            .storage
            .write()
            .map_err(|e| RepositoryError::StorageError(e.to_string()))?;

        Ok(storage.remove(id).is_some())
    }
}

impl Default for FolderRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dashboards::Dashboard;

    #[tokio::test]
    async fn test_save_and_find() {
        let repo = DashboardRepository::new();
        let dashboard = Dashboard::new(
            "Test".to_string(),
            "tenant_1".to_string(),
            "user_1".to_string(),
        );

        repo.save(&dashboard).await.unwrap();

        let found = repo.find_by_id(&dashboard.id).await.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "Test");
    }

    #[tokio::test]
    async fn test_find_all_with_pagination() {
        let repo = DashboardRepository::new();

        for i in 0..10 {
            let dashboard = Dashboard::new(
                format!("Dashboard {}", i),
                "tenant_1".to_string(),
                "user_1".to_string(),
            );
            repo.save(&dashboard).await.unwrap();
        }

        let (page1, total) = repo
            .find_all("tenant_1", None, None, 1, 5)
            .await
            .unwrap();

        assert_eq!(total, 10);
        assert_eq!(page1.len(), 5);

        let (page2, _) = repo
            .find_all("tenant_1", None, None, 2, 5)
            .await
            .unwrap();

        assert_eq!(page2.len(), 5);
    }

    #[tokio::test]
    async fn test_search() {
        let repo = DashboardRepository::new();

        let dashboard1 = Dashboard::new(
            "Sales Dashboard".to_string(),
            "tenant_1".to_string(),
            "user_1".to_string(),
        );
        let dashboard2 = Dashboard::new(
            "Marketing Report".to_string(),
            "tenant_1".to_string(),
            "user_1".to_string(),
        );

        repo.save(&dashboard1).await.unwrap();
        repo.save(&dashboard2).await.unwrap();

        let (results, _) = repo
            .find_all("tenant_1", None, Some("sales"), 1, 10)
            .await
            .unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Sales Dashboard");
    }

    #[tokio::test]
    async fn test_delete() {
        let repo = DashboardRepository::new();
        let dashboard = Dashboard::new(
            "Test".to_string(),
            "tenant_1".to_string(),
            "user_1".to_string(),
        );

        repo.save(&dashboard).await.unwrap();
        let deleted = repo.delete(&dashboard.id).await.unwrap();
        assert!(deleted);

        let found = repo.find_by_id(&dashboard.id).await.unwrap();
        assert!(found.is_none());
    }
}
