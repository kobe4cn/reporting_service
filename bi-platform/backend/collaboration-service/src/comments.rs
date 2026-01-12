//! 增强评论系统模块
//!
//! 提供评论线程、@提及解析、附件管理、表情反应等高级功能

use crate::models::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 评论模块错误
#[derive(Debug, Error)]
pub enum CommentError {
    #[error("评论未找到: {0}")]
    NotFound(String),

    #[error("无权限: {0}")]
    Unauthorized(String),

    #[error("评论已锁定")]
    CommentLocked,

    #[error("附件上传失败: {0}")]
    AttachmentError(String),

    #[error("存储错误: {0}")]
    StorageError(String),
}

/// 评论线程
#[derive(Debug, Clone, Serialize)]
pub struct CommentThread {
    /// 根评论
    pub root: Comment,
    /// 回复列表（按时间排序）
    pub replies: Vec<Comment>,
    /// 回复总数
    pub reply_count: usize,
    /// 参与者 ID 列表
    pub participants: Vec<String>,
    /// 最后回复时间
    pub last_reply_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// 评论树节点
#[derive(Debug, Clone, Serialize)]
pub struct CommentTreeNode {
    pub comment: Comment,
    pub children: Vec<CommentTreeNode>,
    pub depth: usize,
}

/// 提及信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mention {
    /// 被提及的用户 ID
    pub user_id: String,
    /// 用户名
    pub username: String,
    /// 在原文中的起始位置
    pub start_index: usize,
    /// 在原文中的结束位置
    pub end_index: usize,
}

/// 解析后的评论内容
#[derive(Debug, Clone, Serialize)]
pub struct ParsedContent {
    /// 原始内容
    pub raw: String,
    /// HTML 渲染后的内容
    pub html: String,
    /// 提及列表
    pub mentions: Vec<Mention>,
    /// 链接列表
    pub links: Vec<String>,
}

/// 反应统计
#[derive(Debug, Clone, Serialize)]
pub struct ReactionStats {
    /// 表情 -> 数量
    pub counts: HashMap<String, usize>,
    /// 表情 -> 用户列表
    pub users: HashMap<String, Vec<String>>,
    /// 总反应数
    pub total: usize,
}

/// 评论查询选项
#[derive(Debug, Clone, Deserialize)]
pub struct CommentQueryOptions {
    /// 资源 ID
    pub resource_id: String,
    /// 资源类型
    pub resource_type: ResourceType,
    /// 是否只获取根评论
    pub root_only: bool,
    /// 是否包含已解决的评论
    pub include_resolved: bool,
    /// 排序方式
    pub sort_by: CommentSortBy,
    /// 限制数量
    pub limit: usize,
    /// 偏移量
    pub offset: usize,
}

/// 评论排序方式
#[derive(Debug, Clone, Copy, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CommentSortBy {
    /// 按创建时间倒序（最新优先）
    #[default]
    Newest,
    /// 按创建时间正序（最早优先）
    Oldest,
    /// 按反应数量
    MostReactions,
    /// 按回复数量
    MostReplies,
}

/// 评论仓储扩展
pub struct CommentRepository {
    comments: RwLock<HashMap<String, Comment>>,
    /// 附件存储
    attachments: RwLock<HashMap<String, Vec<Attachment>>>,
}

impl CommentRepository {
    pub fn new() -> Self {
        Self {
            comments: RwLock::new(HashMap::new()),
            attachments: RwLock::new(HashMap::new()),
        }
    }

    /// 创建评论
    pub async fn create(&self, comment: Comment) -> Result<Comment, CommentError> {
        let mut comments = self.comments.write().await;
        comments.insert(comment.id.clone(), comment.clone());
        Ok(comment)
    }

    /// 获取评论
    pub async fn get(&self, id: &str) -> Result<Comment, CommentError> {
        let comments = self.comments.read().await;
        comments
            .get(id)
            .cloned()
            .ok_or_else(|| CommentError::NotFound(id.to_string()))
    }

    /// 更新评论
    pub async fn update(&self, comment: Comment) -> Result<Comment, CommentError> {
        let mut comments = self.comments.write().await;
        if !comments.contains_key(&comment.id) {
            return Err(CommentError::NotFound(comment.id));
        }
        comments.insert(comment.id.clone(), comment.clone());
        Ok(comment)
    }

    /// 删除评论
    pub async fn delete(&self, id: &str) -> Result<(), CommentError> {
        let mut comments = self.comments.write().await;
        comments.remove(id);
        Ok(())
    }

    /// 获取资源的所有评论
    pub async fn list_by_resource(
        &self,
        resource_id: &str,
        resource_type: ResourceType,
    ) -> Result<Vec<Comment>, CommentError> {
        let comments = self.comments.read().await;
        let mut result: Vec<Comment> = comments
            .values()
            .filter(|c| c.resource_id == resource_id && c.resource_type == resource_type)
            .cloned()
            .collect();
        result.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        Ok(result)
    }

    /// 获取评论的回复
    pub async fn get_replies(&self, parent_id: &str) -> Result<Vec<Comment>, CommentError> {
        let comments = self.comments.read().await;
        let mut result: Vec<Comment> = comments
            .values()
            .filter(|c| c.parent_id.as_deref() == Some(parent_id))
            .cloned()
            .collect();
        result.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        Ok(result)
    }

    /// 添加附件
    pub async fn add_attachment(
        &self,
        comment_id: &str,
        attachment: Attachment,
    ) -> Result<(), CommentError> {
        let mut attachments = self.attachments.write().await;
        attachments
            .entry(comment_id.to_string())
            .or_default()
            .push(attachment);
        Ok(())
    }

    /// 获取评论附件
    pub async fn get_attachments(&self, comment_id: &str) -> Result<Vec<Attachment>, CommentError> {
        let attachments = self.attachments.read().await;
        Ok(attachments.get(comment_id).cloned().unwrap_or_default())
    }

    /// 删除附件
    pub async fn remove_attachment(
        &self,
        comment_id: &str,
        attachment_id: &str,
    ) -> Result<(), CommentError> {
        let mut attachments = self.attachments.write().await;
        if let Some(comment_attachments) = attachments.get_mut(comment_id) {
            comment_attachments.retain(|a| a.id != attachment_id);
        }
        Ok(())
    }
}

impl Default for CommentRepository {
    fn default() -> Self {
        Self::new()
    }
}

/// 评论服务
pub struct CommentService {
    repository: Arc<CommentRepository>,
}

impl CommentService {
    pub fn new(repository: Arc<CommentRepository>) -> Self {
        Self { repository }
    }

    /// 创建评论
    pub async fn create_comment(
        &self,
        resource_id: &str,
        resource_type: ResourceType,
        author_id: &str,
        content: &str,
        parent_id: Option<String>,
    ) -> Result<Comment, CommentError> {
        let parsed = self.parse_content(content);

        let comment = Comment {
            id: uuid::Uuid::new_v4().to_string(),
            resource_id: resource_id.to_string(),
            resource_type,
            author_id: author_id.to_string(),
            parent_id,
            content: content.to_string(),
            mentions: parsed.mentions.iter().map(|m| m.user_id.clone()).collect(),
            attachments: vec![],
            reactions: vec![],
            is_resolved: false,
            resolved_by: None,
            resolved_at: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        self.repository.create(comment).await
    }

    /// 编辑评论
    pub async fn edit_comment(
        &self,
        comment_id: &str,
        new_content: &str,
        editor_id: &str,
    ) -> Result<Comment, CommentError> {
        let mut comment = self.repository.get(comment_id).await?;

        // 只有作者可以编辑
        if comment.author_id != editor_id {
            return Err(CommentError::Unauthorized("只有作者可以编辑评论".to_string()));
        }

        let parsed = self.parse_content(new_content);

        comment.content = new_content.to_string();
        comment.mentions = parsed.mentions.iter().map(|m| m.user_id.clone()).collect();
        comment.updated_at = chrono::Utc::now();

        self.repository.update(comment).await
    }

    /// 删除评论
    pub async fn delete_comment(
        &self,
        comment_id: &str,
        deleter_id: &str,
    ) -> Result<(), CommentError> {
        let comment = self.repository.get(comment_id).await?;

        // 只有作者可以删除
        if comment.author_id != deleter_id {
            return Err(CommentError::Unauthorized("只有作者可以删除评论".to_string()));
        }

        self.repository.delete(comment_id).await
    }

    /// 解决评论
    pub async fn resolve_comment(
        &self,
        comment_id: &str,
        resolved_by: &str,
    ) -> Result<Comment, CommentError> {
        let mut comment = self.repository.get(comment_id).await?;

        comment.is_resolved = true;
        comment.resolved_by = Some(resolved_by.to_string());
        comment.resolved_at = Some(chrono::Utc::now());
        comment.updated_at = chrono::Utc::now();

        self.repository.update(comment).await
    }

    /// 重新打开评论
    pub async fn reopen_comment(&self, comment_id: &str) -> Result<Comment, CommentError> {
        let mut comment = self.repository.get(comment_id).await?;

        comment.is_resolved = false;
        comment.resolved_by = None;
        comment.resolved_at = None;
        comment.updated_at = chrono::Utc::now();

        self.repository.update(comment).await
    }

    /// 添加反应
    pub async fn add_reaction(
        &self,
        comment_id: &str,
        user_id: &str,
        emoji: &str,
    ) -> Result<Comment, CommentError> {
        let mut comment = self.repository.get(comment_id).await?;

        // 检查是否已存在相同反应
        if !comment
            .reactions
            .iter()
            .any(|r| r.user_id == user_id && r.emoji == emoji)
        {
            comment.reactions.push(Reaction {
                emoji: emoji.to_string(),
                user_id: user_id.to_string(),
                created_at: chrono::Utc::now(),
            });
        }

        self.repository.update(comment).await
    }

    /// 移除反应
    pub async fn remove_reaction(
        &self,
        comment_id: &str,
        user_id: &str,
        emoji: &str,
    ) -> Result<Comment, CommentError> {
        let mut comment = self.repository.get(comment_id).await?;

        comment
            .reactions
            .retain(|r| !(r.user_id == user_id && r.emoji == emoji));

        self.repository.update(comment).await
    }

    /// 获取评论线程
    pub async fn get_thread(&self, root_comment_id: &str) -> Result<CommentThread, CommentError> {
        let root = self.repository.get(root_comment_id).await?;
        let replies = self.repository.get_replies(root_comment_id).await?;

        let mut participants: Vec<String> = vec![root.author_id.clone()];
        let mut last_reply_at: Option<chrono::DateTime<chrono::Utc>> = None;

        for reply in &replies {
            if !participants.contains(&reply.author_id) {
                participants.push(reply.author_id.clone());
            }
            if last_reply_at.is_none() || Some(reply.created_at) > last_reply_at {
                last_reply_at = Some(reply.created_at);
            }
        }

        Ok(CommentThread {
            reply_count: replies.len(),
            root,
            replies,
            participants,
            last_reply_at,
        })
    }

    /// 获取资源的所有评论线程
    pub async fn get_resource_threads(
        &self,
        resource_id: &str,
        resource_type: ResourceType,
        include_resolved: bool,
    ) -> Result<Vec<CommentThread>, CommentError> {
        let comments = self
            .repository
            .list_by_resource(resource_id, resource_type)
            .await?;

        // 筛选根评论
        let root_comments: Vec<&Comment> = comments
            .iter()
            .filter(|c| c.parent_id.is_none())
            .filter(|c| include_resolved || !c.is_resolved)
            .collect();

        let mut threads = Vec::new();
        for root in root_comments {
            let thread = self.get_thread(&root.id).await?;
            threads.push(thread);
        }

        // 按最后活动时间排序
        threads.sort_by(|a, b| {
            let a_time = a.last_reply_at.unwrap_or(a.root.created_at);
            let b_time = b.last_reply_at.unwrap_or(b.root.created_at);
            b_time.cmp(&a_time)
        });

        Ok(threads)
    }

    /// 构建评论树
    pub async fn build_comment_tree(
        &self,
        resource_id: &str,
        resource_type: ResourceType,
    ) -> Result<Vec<CommentTreeNode>, CommentError> {
        let comments = self
            .repository
            .list_by_resource(resource_id, resource_type)
            .await?;

        // 构建 ID -> 评论映射
        let comment_map: HashMap<String, Comment> =
            comments.iter().cloned().map(|c| (c.id.clone(), c)).collect();

        // 构建父子关系
        let mut children_map: HashMap<String, Vec<String>> = HashMap::new();
        let mut root_ids: Vec<String> = Vec::new();

        for comment in &comments {
            if let Some(ref parent_id) = comment.parent_id {
                children_map
                    .entry(parent_id.clone())
                    .or_default()
                    .push(comment.id.clone());
            } else {
                root_ids.push(comment.id.clone());
            }
        }

        // 递归构建树
        fn build_node(
            comment_id: &str,
            comment_map: &HashMap<String, Comment>,
            children_map: &HashMap<String, Vec<String>>,
            depth: usize,
        ) -> Option<CommentTreeNode> {
            let comment = comment_map.get(comment_id)?;

            let children: Vec<CommentTreeNode> = children_map
                .get(comment_id)
                .map(|child_ids| {
                    child_ids
                        .iter()
                        .filter_map(|id| build_node(id, comment_map, children_map, depth + 1))
                        .collect()
                })
                .unwrap_or_default();

            Some(CommentTreeNode {
                comment: comment.clone(),
                children,
                depth,
            })
        }

        let tree: Vec<CommentTreeNode> = root_ids
            .iter()
            .filter_map(|id| build_node(id, &comment_map, &children_map, 0))
            .collect();

        Ok(tree)
    }

    /// 获取反应统计
    pub fn get_reaction_stats(&self, comment: &Comment) -> ReactionStats {
        let mut counts: HashMap<String, usize> = HashMap::new();
        let mut users: HashMap<String, Vec<String>> = HashMap::new();

        for reaction in &comment.reactions {
            *counts.entry(reaction.emoji.clone()).or_insert(0) += 1;
            users
                .entry(reaction.emoji.clone())
                .or_default()
                .push(reaction.user_id.clone());
        }

        ReactionStats {
            total: comment.reactions.len(),
            counts,
            users,
        }
    }

    /// 解析评论内容
    pub fn parse_content(&self, content: &str) -> ParsedContent {
        let mut mentions = Vec::new();
        let mut html = content.to_string();

        // 解析 @提及
        let mention_regex = regex::Regex::new(r"@\[([^\]]+)\]\(([^)]+)\)").unwrap();
        for cap in mention_regex.captures_iter(content) {
            let username = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            let user_id = cap.get(2).map(|m| m.as_str()).unwrap_or("");
            let match_start = cap.get(0).map(|m| m.start()).unwrap_or(0);
            let match_end = cap.get(0).map(|m| m.end()).unwrap_or(0);

            mentions.push(Mention {
                user_id: user_id.to_string(),
                username: username.to_string(),
                start_index: match_start,
                end_index: match_end,
            });
        }

        // 转换为 HTML
        html = mention_regex
            .replace_all(&html, r#"<span class="mention" data-user-id="$2">@$1</span>"#)
            .to_string();

        // 解析链接
        let link_regex = regex::Regex::new(r"https?://[^\s]+").unwrap();
        let links: Vec<String> = link_regex
            .find_iter(content)
            .map(|m| m.as_str().to_string())
            .collect();

        // 转换链接为可点击
        html = link_regex
            .replace_all(&html, r#"<a href="$0" target="_blank">$0</a>"#)
            .to_string();

        ParsedContent {
            raw: content.to_string(),
            html,
            mentions,
            links,
        }
    }

    /// 添加附件
    pub async fn add_attachment(
        &self,
        comment_id: &str,
        name: &str,
        content_type: &str,
        size: i64,
        url: &str,
    ) -> Result<Attachment, CommentError> {
        let attachment = Attachment {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
            content_type: content_type.to_string(),
            size,
            url: url.to_string(),
        };

        self.repository.add_attachment(comment_id, attachment.clone()).await?;

        Ok(attachment)
    }

    /// 获取评论统计
    pub async fn get_resource_comment_stats(
        &self,
        resource_id: &str,
        resource_type: ResourceType,
    ) -> Result<CommentStats, CommentError> {
        let comments = self
            .repository
            .list_by_resource(resource_id, resource_type)
            .await?;

        let total = comments.len();
        let resolved = comments.iter().filter(|c| c.is_resolved).count();
        let unresolved = total - resolved;

        let mut participants: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut total_reactions = 0;

        for comment in &comments {
            participants.insert(comment.author_id.clone());
            total_reactions += comment.reactions.len();
        }

        Ok(CommentStats {
            total_comments: total,
            resolved_comments: resolved,
            unresolved_comments: unresolved,
            total_participants: participants.len(),
            total_reactions,
        })
    }
}

/// 评论统计
#[derive(Debug, Clone, Serialize)]
pub struct CommentStats {
    pub total_comments: usize,
    pub resolved_comments: usize,
    pub unresolved_comments: usize,
    pub total_participants: usize,
    pub total_reactions: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_service() -> CommentService {
        let repo = Arc::new(CommentRepository::new());
        CommentService::new(repo)
    }

    #[tokio::test]
    async fn test_create_and_reply() {
        let service = create_test_service();

        // 创建根评论
        let root = service
            .create_comment(
                "dashboard-1",
                ResourceType::Dashboard,
                "user-1",
                "这个仪表盘很棒！",
                None,
            )
            .await
            .unwrap();

        // 创建回复
        let reply = service
            .create_comment(
                "dashboard-1",
                ResourceType::Dashboard,
                "user-2",
                "同意！",
                Some(root.id.clone()),
            )
            .await
            .unwrap();

        // 获取线程
        let thread = service.get_thread(&root.id).await.unwrap();
        assert_eq!(thread.replies.len(), 1);
        assert_eq!(thread.participants.len(), 2);
    }

    #[tokio::test]
    async fn test_reactions() {
        let service = create_test_service();

        // 创建评论
        let comment = service
            .create_comment(
                "report-1",
                ResourceType::Report,
                "user-1",
                "测试评论",
                None,
            )
            .await
            .unwrap();

        // 添加反应
        service
            .add_reaction(&comment.id, "user-2", "thumbs_up")
            .await
            .unwrap();
        service
            .add_reaction(&comment.id, "user-3", "thumbs_up")
            .await
            .unwrap();
        service
            .add_reaction(&comment.id, "user-2", "heart")
            .await
            .unwrap();

        // 获取评论并检查反应
        let updated = service.repository.get(&comment.id).await.unwrap();
        let stats = service.get_reaction_stats(&updated);

        assert_eq!(stats.total, 3);
        assert_eq!(*stats.counts.get("thumbs_up").unwrap(), 2);
        assert_eq!(*stats.counts.get("heart").unwrap(), 1);
    }

    #[tokio::test]
    async fn test_resolve_comment() {
        let service = create_test_service();

        let comment = service
            .create_comment(
                "chart-1",
                ResourceType::Chart,
                "user-1",
                "这里有个问题",
                None,
            )
            .await
            .unwrap();

        // 解决评论
        let resolved = service.resolve_comment(&comment.id, "user-2").await.unwrap();
        assert!(resolved.is_resolved);
        assert_eq!(resolved.resolved_by, Some("user-2".to_string()));

        // 重新打开
        let reopened = service.reopen_comment(&comment.id).await.unwrap();
        assert!(!reopened.is_resolved);
        assert!(reopened.resolved_by.is_none());
    }

    #[test]
    fn test_parse_content() {
        let service = create_test_service();

        let content = "Hello @[张三](user-123)! Check this link: https://example.com";
        let parsed = service.parse_content(content);

        assert_eq!(parsed.mentions.len(), 1);
        assert_eq!(parsed.mentions[0].user_id, "user-123");
        assert_eq!(parsed.mentions[0].username, "张三");
        assert_eq!(parsed.links.len(), 1);
        assert!(parsed.html.contains("class=\"mention\""));
    }

    #[tokio::test]
    async fn test_comment_tree() {
        let service = create_test_service();

        // 创建嵌套评论
        let root = service
            .create_comment("ds-1", ResourceType::Dataset, "u1", "根评论", None)
            .await
            .unwrap();

        let reply1 = service
            .create_comment("ds-1", ResourceType::Dataset, "u2", "回复1", Some(root.id.clone()))
            .await
            .unwrap();

        let _reply1_1 = service
            .create_comment("ds-1", ResourceType::Dataset, "u3", "回复1.1", Some(reply1.id.clone()))
            .await
            .unwrap();

        let _reply2 = service
            .create_comment("ds-1", ResourceType::Dataset, "u4", "回复2", Some(root.id.clone()))
            .await
            .unwrap();

        // 构建树
        let tree = service
            .build_comment_tree("ds-1", ResourceType::Dataset)
            .await
            .unwrap();

        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].children.len(), 2);
        assert_eq!(tree[0].depth, 0);

        // 找到 reply1 的节点
        let reply1_node = tree[0].children.iter().find(|n| n.comment.content == "回复1").unwrap();
        assert_eq!(reply1_node.children.len(), 1);
        assert_eq!(reply1_node.depth, 1);
    }
}
