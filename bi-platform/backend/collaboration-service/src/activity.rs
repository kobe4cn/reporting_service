//! 活动动态模块
//!
//! 记录用户在系统中的各种操作活动，提供活动日志查询和时间线视图

use crate::models::{ActivityAction, ActivityLog, ResourceType};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 活动模块错误
#[derive(Debug, Error)]
pub enum ActivityError {
    #[error("活动记录未找到: {0}")]
    NotFound(String),

    #[error("存储错误: {0}")]
    StorageError(String),

    #[error("无效参数: {0}")]
    InvalidParameter(String),
}

/// 活动查询过滤器
#[derive(Debug, Clone, Deserialize)]
pub struct ActivityFilter {
    /// 用户 ID 过滤
    pub user_id: Option<String>,
    /// 租户 ID
    pub tenant_id: Option<String>,
    /// 资源类型过滤
    pub resource_type: Option<ResourceType>,
    /// 资源 ID 过滤
    pub resource_id: Option<String>,
    /// 操作类型过滤
    pub action: Option<ActivityAction>,
    /// 开始时间
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    /// 结束时间
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
    /// 工作空间 ID
    pub workspace_id: Option<String>,
}

/// 活动统计
#[derive(Debug, Clone, Serialize)]
pub struct ActivityStats {
    /// 总活动数
    pub total_count: i64,
    /// 按操作类型统计
    pub by_action: HashMap<String, i64>,
    /// 按资源类型统计
    pub by_resource_type: HashMap<String, i64>,
    /// 活跃用户数
    pub active_users: i64,
    /// 统计时间范围
    pub period_start: chrono::DateTime<chrono::Utc>,
    pub period_end: chrono::DateTime<chrono::Utc>,
}

/// 时间线项目
#[derive(Debug, Clone, Serialize)]
pub struct TimelineItem {
    pub id: String,
    pub user_id: String,
    pub user_name: Option<String>,
    pub user_avatar: Option<String>,
    pub action: ActivityAction,
    pub resource_type: ResourceType,
    pub resource_id: String,
    pub resource_name: String,
    pub description: String,
    pub details: HashMap<String, serde_json::Value>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 相对时间描述（如"5分钟前"）
    pub relative_time: String,
}

/// 分组后的时间线
#[derive(Debug, Clone, Serialize)]
pub struct GroupedTimeline {
    /// 日期字符串（如 "2024-01-15"）
    pub date: String,
    /// 该日期的活动项目
    pub items: Vec<TimelineItem>,
}

/// 活动仓储
pub struct ActivityRepository {
    activities: RwLock<Vec<ActivityLog>>,
}

impl ActivityRepository {
    pub fn new() -> Self {
        Self {
            activities: RwLock::new(Vec::new()),
        }
    }

    /// 记录活动
    pub async fn record(&self, activity: ActivityLog) -> Result<ActivityLog, ActivityError> {
        let mut activities = self.activities.write().await;
        activities.push(activity.clone());
        Ok(activity)
    }

    /// 查询活动列表
    pub async fn list(
        &self,
        filter: &ActivityFilter,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<ActivityLog>, ActivityError> {
        let activities = self.activities.read().await;

        let filtered: Vec<ActivityLog> = activities
            .iter()
            .filter(|a| {
                // 应用过滤条件
                if let Some(ref user_id) = filter.user_id {
                    if &a.user_id != user_id {
                        return false;
                    }
                }
                if let Some(ref tenant_id) = filter.tenant_id {
                    if &a.tenant_id != tenant_id {
                        return false;
                    }
                }
                if let Some(ref resource_type) = filter.resource_type {
                    if &a.resource_type != resource_type {
                        return false;
                    }
                }
                if let Some(ref resource_id) = filter.resource_id {
                    if &a.resource_id != resource_id {
                        return false;
                    }
                }
                if let Some(ref action) = filter.action {
                    if &a.action != action {
                        return false;
                    }
                }
                if let Some(ref start_time) = filter.start_time {
                    if &a.created_at < start_time {
                        return false;
                    }
                }
                if let Some(ref end_time) = filter.end_time {
                    if &a.created_at > end_time {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();

        // 按时间倒序排列
        let mut sorted = filtered;
        sorted.sort_by(|a, b| b.created_at.cmp(&a.created_at));

        // 分页
        Ok(sorted.into_iter().skip(offset).take(limit).collect())
    }

    /// 获取活动统计
    pub async fn get_stats(
        &self,
        filter: &ActivityFilter,
    ) -> Result<ActivityStats, ActivityError> {
        let activities = self.activities.read().await;

        let now = chrono::Utc::now();
        let period_start = filter.start_time.unwrap_or(now - chrono::Duration::days(7));
        let period_end = filter.end_time.unwrap_or(now);

        let filtered: Vec<&ActivityLog> = activities
            .iter()
            .filter(|a| {
                a.created_at >= period_start && a.created_at <= period_end
            })
            .filter(|a| {
                if let Some(ref tenant_id) = filter.tenant_id {
                    &a.tenant_id == tenant_id
                } else {
                    true
                }
            })
            .collect();

        let mut by_action: HashMap<String, i64> = HashMap::new();
        let mut by_resource_type: HashMap<String, i64> = HashMap::new();
        let mut users: std::collections::HashSet<String> = std::collections::HashSet::new();

        for activity in &filtered {
            let action_str = format!("{:?}", activity.action).to_lowercase();
            *by_action.entry(action_str).or_insert(0) += 1;

            let resource_type_str = format!("{:?}", activity.resource_type).to_lowercase();
            *by_resource_type.entry(resource_type_str).or_insert(0) += 1;

            users.insert(activity.user_id.clone());
        }

        Ok(ActivityStats {
            total_count: filtered.len() as i64,
            by_action,
            by_resource_type,
            active_users: users.len() as i64,
            period_start,
            period_end,
        })
    }

    /// 删除旧活动（保留策略）
    pub async fn cleanup(&self, before: chrono::DateTime<chrono::Utc>) -> Result<usize, ActivityError> {
        let mut activities = self.activities.write().await;
        let original_len = activities.len();
        activities.retain(|a| a.created_at >= before);
        Ok(original_len - activities.len())
    }
}

impl Default for ActivityRepository {
    fn default() -> Self {
        Self::new()
    }
}

/// 活动服务
pub struct ActivityService {
    repository: Arc<ActivityRepository>,
}

impl ActivityService {
    pub fn new(repository: Arc<ActivityRepository>) -> Self {
        Self { repository }
    }

    /// 记录活动
    pub async fn record_activity(
        &self,
        tenant_id: &str,
        user_id: &str,
        action: ActivityAction,
        resource_type: ResourceType,
        resource_id: &str,
        resource_name: &str,
        details: HashMap<String, serde_json::Value>,
        ip_address: Option<String>,
        user_agent: Option<String>,
    ) -> Result<ActivityLog, ActivityError> {
        let activity = ActivityLog {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            user_id: user_id.to_string(),
            action,
            resource_type,
            resource_id: resource_id.to_string(),
            resource_name: resource_name.to_string(),
            details,
            ip_address,
            user_agent,
            created_at: chrono::Utc::now(),
        };

        self.repository.record(activity).await
    }

    /// 获取用户活动时间线
    pub async fn get_user_timeline(
        &self,
        user_id: &str,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<TimelineItem>, ActivityError> {
        let filter = ActivityFilter {
            user_id: Some(user_id.to_string()),
            tenant_id: None,
            resource_type: None,
            resource_id: None,
            action: None,
            start_time: None,
            end_time: None,
            workspace_id: None,
        };

        let activities = self.repository.list(&filter, limit, offset).await?;
        Ok(activities.into_iter().map(|a| self.to_timeline_item(a)).collect())
    }

    /// 获取资源活动时间线
    pub async fn get_resource_timeline(
        &self,
        resource_id: &str,
        resource_type: ResourceType,
        limit: usize,
    ) -> Result<Vec<TimelineItem>, ActivityError> {
        let filter = ActivityFilter {
            user_id: None,
            tenant_id: None,
            resource_type: Some(resource_type),
            resource_id: Some(resource_id.to_string()),
            action: None,
            start_time: None,
            end_time: None,
            workspace_id: None,
        };

        let activities = self.repository.list(&filter, limit, 0).await?;
        Ok(activities.into_iter().map(|a| self.to_timeline_item(a)).collect())
    }

    /// 获取租户活动时间线（按日期分组）
    pub async fn get_tenant_timeline_grouped(
        &self,
        tenant_id: &str,
        days: i64,
    ) -> Result<Vec<GroupedTimeline>, ActivityError> {
        let now = chrono::Utc::now();
        let filter = ActivityFilter {
            user_id: None,
            tenant_id: Some(tenant_id.to_string()),
            resource_type: None,
            resource_id: None,
            action: None,
            start_time: Some(now - chrono::Duration::days(days)),
            end_time: Some(now),
            workspace_id: None,
        };

        let activities = self.repository.list(&filter, 1000, 0).await?;

        // 按日期分组
        let mut grouped: HashMap<String, Vec<TimelineItem>> = HashMap::new();
        for activity in activities {
            let date = activity.created_at.format("%Y-%m-%d").to_string();
            grouped
                .entry(date)
                .or_default()
                .push(self.to_timeline_item(activity));
        }

        // 转换为有序列表
        let mut result: Vec<GroupedTimeline> = grouped
            .into_iter()
            .map(|(date, items)| GroupedTimeline { date, items })
            .collect();
        result.sort_by(|a, b| b.date.cmp(&a.date));

        Ok(result)
    }

    /// 查询活动
    pub async fn query_activities(
        &self,
        filter: ActivityFilter,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<ActivityLog>, ActivityError> {
        self.repository.list(&filter, limit, offset).await
    }

    /// 获取活动统计
    pub async fn get_activity_stats(
        &self,
        tenant_id: &str,
        start_time: Option<chrono::DateTime<chrono::Utc>>,
        end_time: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<ActivityStats, ActivityError> {
        let filter = ActivityFilter {
            user_id: None,
            tenant_id: Some(tenant_id.to_string()),
            resource_type: None,
            resource_id: None,
            action: None,
            start_time,
            end_time,
            workspace_id: None,
        };

        self.repository.get_stats(&filter).await
    }

    /// 转换为时间线项目
    fn to_timeline_item(&self, activity: ActivityLog) -> TimelineItem {
        let description = self.generate_description(&activity);
        let relative_time = self.format_relative_time(activity.created_at);

        TimelineItem {
            id: activity.id,
            user_id: activity.user_id,
            user_name: None,
            user_avatar: None,
            action: activity.action,
            resource_type: activity.resource_type,
            resource_id: activity.resource_id,
            resource_name: activity.resource_name,
            description,
            details: activity.details,
            created_at: activity.created_at,
            relative_time,
        }
    }

    /// 生成活动描述
    fn generate_description(&self, activity: &ActivityLog) -> String {
        let action_text = match activity.action {
            ActivityAction::Create => "创建了",
            ActivityAction::Read => "查看了",
            ActivityAction::Update => "更新了",
            ActivityAction::Delete => "删除了",
            ActivityAction::Share => "分享了",
            ActivityAction::Unshare => "取消分享了",
            ActivityAction::Comment => "评论了",
            ActivityAction::Export => "导出了",
            ActivityAction::Subscribe => "订阅了",
            ActivityAction::Unsubscribe => "取消订阅了",
            ActivityAction::Move => "移动了",
            ActivityAction::Copy => "复制了",
        };

        let resource_type_text = match activity.resource_type {
            ResourceType::Dashboard => "仪表盘",
            ResourceType::Report => "报表",
            ResourceType::Dataset => "数据集",
            ResourceType::DataSource => "数据源",
            ResourceType::Chart => "图表",
            ResourceType::Folder => "文件夹",
        };

        format!(
            "{} {} \"{}\"",
            action_text, resource_type_text, activity.resource_name
        )
    }

    /// 格式化相对时间
    fn format_relative_time(&self, time: chrono::DateTime<chrono::Utc>) -> String {
        let now = chrono::Utc::now();
        let duration = now - time;

        if duration.num_seconds() < 60 {
            "刚刚".to_string()
        } else if duration.num_minutes() < 60 {
            format!("{}分钟前", duration.num_minutes())
        } else if duration.num_hours() < 24 {
            format!("{}小时前", duration.num_hours())
        } else if duration.num_days() < 7 {
            format!("{}天前", duration.num_days())
        } else if duration.num_weeks() < 4 {
            format!("{}周前", duration.num_weeks())
        } else {
            time.format("%Y-%m-%d").to_string()
        }
    }

    /// 清理旧活动
    pub async fn cleanup_old_activities(&self, retention_days: i64) -> Result<usize, ActivityError> {
        let before = chrono::Utc::now() - chrono::Duration::days(retention_days);
        self.repository.cleanup(before).await
    }
}

/// 活动记录宏，用于简化活动记录调用
#[macro_export]
macro_rules! record_activity {
    ($service:expr, $tenant_id:expr, $user_id:expr, $action:expr, $resource_type:expr, $resource_id:expr, $resource_name:expr) => {
        $service.record_activity(
            $tenant_id,
            $user_id,
            $action,
            $resource_type,
            $resource_id,
            $resource_name,
            std::collections::HashMap::new(),
            None,
            None,
        )
    };
    ($service:expr, $tenant_id:expr, $user_id:expr, $action:expr, $resource_type:expr, $resource_id:expr, $resource_name:expr, $details:expr) => {
        $service.record_activity(
            $tenant_id,
            $user_id,
            $action,
            $resource_type,
            $resource_id,
            $resource_name,
            $details,
            None,
            None,
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_service() -> ActivityService {
        let repo = Arc::new(ActivityRepository::new());
        ActivityService::new(repo)
    }

    #[tokio::test]
    async fn test_record_and_query_activity() {
        let service = create_test_service();

        // 记录活动
        let activity = service
            .record_activity(
                "tenant-1",
                "user-1",
                ActivityAction::Create,
                ResourceType::Dashboard,
                "dashboard-1",
                "销售仪表盘",
                HashMap::new(),
                Some("127.0.0.1".to_string()),
                None,
            )
            .await
            .unwrap();

        assert_eq!(activity.user_id, "user-1");
        assert_eq!(activity.resource_name, "销售仪表盘");

        // 查询活动
        let filter = ActivityFilter {
            user_id: Some("user-1".to_string()),
            tenant_id: None,
            resource_type: None,
            resource_id: None,
            action: None,
            start_time: None,
            end_time: None,
            workspace_id: None,
        };

        let activities = service.query_activities(filter, 10, 0).await.unwrap();
        assert_eq!(activities.len(), 1);
    }

    #[tokio::test]
    async fn test_user_timeline() {
        let service = create_test_service();

        // 记录多个活动
        for i in 0..5 {
            service
                .record_activity(
                    "tenant-1",
                    "user-1",
                    ActivityAction::Update,
                    ResourceType::Report,
                    &format!("report-{}", i),
                    &format!("报表 {}", i),
                    HashMap::new(),
                    None,
                    None,
                )
                .await
                .unwrap();
        }

        // 获取时间线
        let timeline = service.get_user_timeline("user-1", 10, 0).await.unwrap();
        assert_eq!(timeline.len(), 5);

        // 验证时间线项目包含描述
        for item in &timeline {
            assert!(!item.description.is_empty());
            assert!(!item.relative_time.is_empty());
        }
    }

    #[tokio::test]
    async fn test_activity_stats() {
        let service = create_test_service();

        // 记录不同类型的活动
        service
            .record_activity(
                "tenant-1",
                "user-1",
                ActivityAction::Create,
                ResourceType::Dashboard,
                "d1",
                "仪表盘1",
                HashMap::new(),
                None,
                None,
            )
            .await
            .unwrap();

        service
            .record_activity(
                "tenant-1",
                "user-2",
                ActivityAction::Update,
                ResourceType::Report,
                "r1",
                "报表1",
                HashMap::new(),
                None,
                None,
            )
            .await
            .unwrap();

        // 获取统计
        let stats = service
            .get_activity_stats("tenant-1", None, None)
            .await
            .unwrap();

        assert_eq!(stats.total_count, 2);
        assert_eq!(stats.active_users, 2);
    }

    #[test]
    fn test_relative_time_formatting() {
        let service = create_test_service();
        let now = chrono::Utc::now();

        // 刚刚
        let time1 = now - chrono::Duration::seconds(30);
        assert_eq!(service.format_relative_time(time1), "刚刚");

        // 分钟
        let time2 = now - chrono::Duration::minutes(5);
        assert_eq!(service.format_relative_time(time2), "5分钟前");

        // 小时
        let time3 = now - chrono::Duration::hours(3);
        assert_eq!(service.format_relative_time(time3), "3小时前");

        // 天
        let time4 = now - chrono::Duration::days(2);
        assert_eq!(service.format_relative_time(time4), "2天前");
    }
}
