/**
 * 评论线程组件
 * 显示评论及其回复，支持实时更新
 */

import { useState, useCallback, useEffect } from 'react';
import {
  SpaceBetween,
  Box,
  Button,
  Icon,
  Link,
  Popover,
  Badge,
  Spinner,
} from '@cloudscape-design/components';
import CommentInput from './CommentInput';
import { renderTextWithMentions, MentionableUser } from './MentionPicker';
import type {
  Comment,
  CommentThread as CommentThreadType,
  CommentReaction,
  ShareableResourceType,
  CommentPosition,
} from '@/services/collaboration.service';
import { formatDistanceToNow } from 'date-fns';
import { zhCN } from 'date-fns/locale';

// 常用反应表情
const REACTION_EMOJIS = ['👍', '👎', '❤️', '😀', '😮', '🎉', '🤔', '👀'];

export interface CommentThreadProps {
  /** 评论线程数据 */
  thread: CommentThreadType;
  /** 资源类型 */
  resourceType: ShareableResourceType;
  /** 资源 ID */
  resourceId: string;
  /** 当前用户 ID */
  currentUserId: string;
  /** 搜索可提及用户 */
  onSearchMentions: (query: string) => Promise<MentionableUser[]>;
  /** 创建回复 */
  onCreateReply: (parentId: string, content: string, mentions: Array<{ userId: string; startIndex: number; endIndex: number }>) => Promise<Comment>;
  /** 更新评论 */
  onUpdateComment: (commentId: string, content: string) => Promise<Comment>;
  /** 删除评论 */
  onDeleteComment: (commentId: string) => Promise<void>;
  /** 解决评论 */
  onResolveComment: (commentId: string) => Promise<Comment>;
  /** 重新打开评论 */
  onReopenComment: (commentId: string) => Promise<Comment>;
  /** 添加反应 */
  onAddReaction: (commentId: string, emoji: string) => Promise<CommentReaction[]>;
  /** 移除反应 */
  onRemoveReaction: (commentId: string, emoji: string) => Promise<CommentReaction[]>;
  /** 加载更多回复 */
  onLoadMoreReplies?: (commentId: string, page: number) => Promise<Comment[]>;
  /** 点击用户 */
  onUserClick?: (userId: string) => void;
  /** 是否显示解决按钮 */
  showResolve?: boolean;
}

/**
 * 评论线程组件
 */
export default function CommentThread({
  thread,
  resourceType,
  resourceId,
  currentUserId,
  onSearchMentions,
  onCreateReply,
  onUpdateComment,
  onDeleteComment,
  onResolveComment,
  onReopenComment,
  onAddReaction,
  onRemoveReaction,
  onLoadMoreReplies,
  onUserClick,
  showResolve = true,
}: CommentThreadProps) {
  const [replies, setReplies] = useState<Comment[]>(thread.replies);
  const [isReplying, setIsReplying] = useState(false);
  const [loadingMore, setLoadingMore] = useState(false);
  const [hasMore, setHasMore] = useState(thread.hasMore);
  const [page, setPage] = useState(1);

  // 更新回复列表
  useEffect(() => {
    setReplies(thread.replies);
    setHasMore(thread.hasMore);
  }, [thread]);

  // 创建回复
  const handleCreateReply = useCallback(
    async (content: string, mentions: Array<{ userId: string; startIndex: number; endIndex: number }>) => {
      const newReply = await onCreateReply(thread.rootComment.id, content, mentions);
      setReplies((prev) => [...prev, newReply]);
      setIsReplying(false);
    },
    [thread.rootComment.id, onCreateReply]
  );

  // 加载更多回复
  const handleLoadMore = useCallback(async () => {
    if (!onLoadMoreReplies || loadingMore) return;

    setLoadingMore(true);
    try {
      const moreReplies = await onLoadMoreReplies(thread.rootComment.id, page + 1);
      setReplies((prev) => [...prev, ...moreReplies]);
      setPage((p) => p + 1);
      setHasMore(moreReplies.length > 0);
    } finally {
      setLoadingMore(false);
    }
  }, [thread.rootComment.id, page, onLoadMoreReplies, loadingMore]);

  // 解决/重新打开
  const handleToggleResolve = useCallback(async () => {
    if (thread.rootComment.status === 'resolved') {
      await onReopenComment(thread.rootComment.id);
    } else {
      await onResolveComment(thread.rootComment.id);
    }
  }, [thread.rootComment, onResolveComment, onReopenComment]);

  const isResolved = thread.rootComment.status === 'resolved';

  return (
    <div
      style={{
        borderLeft: `3px solid ${isResolved ? 'var(--color-border-status-success)' : 'var(--color-border-divider-default)'}`,
        paddingLeft: '16px',
        opacity: isResolved ? 0.7 : 1,
      }}
    >
      <SpaceBetween size="m">
        {/* 主评论 */}
        <CommentItem
          comment={thread.rootComment}
          currentUserId={currentUserId}
          onUpdate={onUpdateComment}
          onDelete={onDeleteComment}
          onAddReaction={onAddReaction}
          onRemoveReaction={onRemoveReaction}
          onUserClick={onUserClick}
          onReply={() => setIsReplying(true)}
          showResolve={showResolve}
          onResolve={handleToggleResolve}
          isRoot
        />

        {/* 回复列表 */}
        {replies.length > 0 && (
          <Box margin={{ left: 'l' }}>
            <SpaceBetween size="s">
              {replies.map((reply) => (
                <CommentItem
                  key={reply.id}
                  comment={reply}
                  currentUserId={currentUserId}
                  onUpdate={onUpdateComment}
                  onDelete={async (id) => {
                    await onDeleteComment(id);
                    setReplies((prev) => prev.filter((r) => r.id !== id));
                  }}
                  onAddReaction={onAddReaction}
                  onRemoveReaction={onRemoveReaction}
                  onUserClick={onUserClick}
                />
              ))}

              {/* 加载更多 */}
              {hasMore && (
                <Button
                  variant="link"
                  onClick={handleLoadMore}
                  loading={loadingMore}
                  iconName="caret-down-filled"
                >
                  加载更多回复 ({thread.totalReplies - replies.length} 条)
                </Button>
              )}
            </SpaceBetween>
          </Box>
        )}

        {/* 回复输入框 */}
        {isReplying ? (
          <Box margin={{ left: 'l' }}>
            <CommentInput
              resourceType={resourceType}
              resourceId={resourceId}
              parentId={thread.rootComment.id}
              onSubmit={handleCreateReply}
              onCancel={() => setIsReplying(false)}
              onSearchMentions={onSearchMentions}
              placeholder="回复此评论..."
              autoFocus
              showCancel
              compact
            />
          </Box>
        ) : (
          !isResolved && (
            <Box margin={{ left: 'l' }}>
              <Button variant="link" onClick={() => setIsReplying(true)} iconName="add-plus">
                回复
              </Button>
            </Box>
          )
        )}
      </SpaceBetween>
    </div>
  );
}

// 单条评论组件
interface CommentItemProps {
  comment: Comment;
  currentUserId: string;
  onUpdate: (commentId: string, content: string) => Promise<Comment>;
  onDelete: (commentId: string) => Promise<void>;
  onAddReaction: (commentId: string, emoji: string) => Promise<CommentReaction[]>;
  onRemoveReaction: (commentId: string, emoji: string) => Promise<CommentReaction[]>;
  onUserClick?: (userId: string) => void;
  onReply?: () => void;
  showResolve?: boolean;
  onResolve?: () => void;
  isRoot?: boolean;
}

function CommentItem({
  comment,
  currentUserId,
  onUpdate,
  onDelete,
  onAddReaction,
  onRemoveReaction,
  onUserClick,
  onReply,
  showResolve,
  onResolve,
  isRoot,
}: CommentItemProps) {
  const [isEditing, setIsEditing] = useState(false);
  const [editContent, setEditContent] = useState(comment.content);
  const [isUpdating, setIsUpdating] = useState(false);
  const [isDeleting, setIsDeleting] = useState(false);
  const [reactions, setReactions] = useState<CommentReaction[]>(comment.reactions || []);

  const isOwner = comment.createdBy === currentUserId;
  const isResolved = comment.status === 'resolved';

  // 更新评论
  const handleUpdate = useCallback(async () => {
    if (!editContent.trim()) return;
    setIsUpdating(true);
    try {
      await onUpdate(comment.id, editContent.trim());
      setIsEditing(false);
    } finally {
      setIsUpdating(false);
    }
  }, [comment.id, editContent, onUpdate]);

  // 删除评论
  const handleDelete = useCallback(async () => {
    setIsDeleting(true);
    try {
      await onDelete(comment.id);
    } finally {
      setIsDeleting(false);
    }
  }, [comment.id, onDelete]);

  // 切换反应
  const handleToggleReaction = useCallback(
    async (emoji: string) => {
      const existingReaction = reactions.find((r) => r.emoji === emoji);
      const hasReacted = existingReaction?.hasReacted;

      try {
        let newReactions: CommentReaction[];
        if (hasReacted) {
          newReactions = await onRemoveReaction(comment.id, emoji);
        } else {
          newReactions = await onAddReaction(comment.id, emoji);
        }
        setReactions(newReactions);
      } catch (err) {
        console.error('反应操作失败:', err);
      }
    },
    [comment.id, reactions, onAddReaction, onRemoveReaction]
  );

  // 格式化时间
  const formatTime = (dateString: string) => {
    try {
      return formatDistanceToNow(new Date(dateString), {
        addSuffix: true,
        locale: zhCN,
      });
    } catch {
      return dateString;
    }
  };

  return (
    <div>
      <SpaceBetween size="xs">
        {/* 头部：用户信息和操作 */}
        <Box>
          <SpaceBetween direction="horizontal" size="xs">
            {/* 头像 */}
            {comment.createdByAvatarUrl ? (
              <img
                src={comment.createdByAvatarUrl}
                alt={comment.createdByName}
                style={{
                  width: '32px',
                  height: '32px',
                  borderRadius: '50%',
                  objectFit: 'cover',
                }}
              />
            ) : (
              <div
                style={{
                  width: '32px',
                  height: '32px',
                  borderRadius: '50%',
                  backgroundColor: 'var(--color-background-button-normal-default)',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                }}
              >
                <Icon name="user-profile" size="small" />
              </div>
            )}

            {/* 用户名和时间 */}
            <Box>
              <SpaceBetween direction="horizontal" size="xxs">
                <Link
                  variant="secondary"
                  onFollow={(e) => {
                    e.preventDefault();
                    onUserClick?.(comment.createdBy);
                  }}
                >
                  <Box fontWeight="bold">{comment.createdByName}</Box>
                </Link>
                <Box variant="small" color="text-body-secondary">
                  {formatTime(comment.createdAt)}
                </Box>
                {comment.updatedAt && comment.updatedAt !== comment.createdAt && (
                  <Box variant="small" color="text-body-secondary">
                    (已编辑)
                  </Box>
                )}
                {isResolved && (
                  <Badge color="green">已解决</Badge>
                )}
              </SpaceBetween>
            </Box>

            {/* 操作按钮 */}
            <div style={{ marginLeft: 'auto' }}>
              <SpaceBetween direction="horizontal" size="xxs">
                {isRoot && showResolve && (
                  <Button
                    variant="icon"
                    iconName={isResolved ? 'undo' : 'status-positive'}
                    onClick={onResolve}
                    ariaLabel={isResolved ? '重新打开' : '标记为已解决'}
                  />
                )}
                {isOwner && !isEditing && (
                  <>
                    <Button
                      variant="icon"
                      iconName="edit"
                      onClick={() => setIsEditing(true)}
                      ariaLabel="编辑"
                    />
                    <Popover
                      position="bottom"
                      size="small"
                      dismissButton={false}
                      content={
                        <SpaceBetween size="xs">
                          <Box>确定要删除这条评论吗？</Box>
                          <SpaceBetween direction="horizontal" size="xs">
                            <Button
                              variant="primary"
                              onClick={handleDelete}
                              loading={isDeleting}
                            >
                              删除
                            </Button>
                          </SpaceBetween>
                        </SpaceBetween>
                      }
                    >
                      <Button
                        variant="icon"
                        iconName="remove"
                        ariaLabel="删除"
                      />
                    </Popover>
                  </>
                )}
              </SpaceBetween>
            </div>
          </SpaceBetween>
        </Box>

        {/* 内容 */}
        <Box margin={{ left: 'xxl' }}>
          {isEditing ? (
            <SpaceBetween size="xs">
              <textarea
                value={editContent}
                onChange={(e) => setEditContent(e.target.value)}
                style={{
                  width: '100%',
                  minHeight: '60px',
                  padding: '8px',
                  border: '1px solid var(--color-border-input-default)',
                  borderRadius: '4px',
                  resize: 'vertical',
                }}
              />
              <SpaceBetween direction="horizontal" size="xs">
                <Button onClick={() => setIsEditing(false)}>取消</Button>
                <Button
                  variant="primary"
                  onClick={handleUpdate}
                  loading={isUpdating}
                  disabled={!editContent.trim()}
                >
                  保存
                </Button>
              </SpaceBetween>
            </SpaceBetween>
          ) : (
            <Box>{renderTextWithMentions(comment.content, onUserClick)}</Box>
          )}
        </Box>

        {/* 反应和操作 */}
        {!isEditing && (
          <Box margin={{ left: 'xxl' }}>
            <SpaceBetween direction="horizontal" size="xs">
              {/* 已有反应 */}
              {reactions.map((reaction) => (
                <Button
                  key={reaction.emoji}
                  variant={reaction.hasReacted ? 'primary' : 'normal'}
                  onClick={() => handleToggleReaction(reaction.emoji)}
                >
                  {reaction.emoji} {reaction.count}
                </Button>
              ))}

              {/* 添加反应 */}
              <Popover
                position="bottom"
                size="small"
                dismissButton={false}
                content={
                  <SpaceBetween direction="horizontal" size="xxs">
                    {REACTION_EMOJIS.map((emoji) => (
                      <Button
                        key={emoji}
                        variant="icon"
                        onClick={() => handleToggleReaction(emoji)}
                      >
                        {emoji}
                      </Button>
                    ))}
                  </SpaceBetween>
                }
              >
                <Button variant="icon" iconName="add-plus" ariaLabel="添加反应" />
              </Popover>

              {/* 回复按钮 */}
              {onReply && !isResolved && (
                <Button variant="link" onClick={onReply}>
                  回复
                </Button>
              )}
            </SpaceBetween>
          </Box>
        )}
      </SpaceBetween>
    </div>
  );
}

// 评论列表组件
export interface CommentListProps {
  resourceType: ShareableResourceType;
  resourceId: string;
  threads: CommentThreadType[];
  currentUserId: string;
  onSearchMentions: (query: string) => Promise<MentionableUser[]>;
  onCreateComment: (content: string, mentions: Array<{ userId: string; startIndex: number; endIndex: number }>, position?: CommentPosition) => Promise<Comment>;
  onCreateReply: (parentId: string, content: string, mentions: Array<{ userId: string; startIndex: number; endIndex: number }>) => Promise<Comment>;
  onUpdateComment: (commentId: string, content: string) => Promise<Comment>;
  onDeleteComment: (commentId: string) => Promise<void>;
  onResolveComment: (commentId: string) => Promise<Comment>;
  onReopenComment: (commentId: string) => Promise<Comment>;
  onAddReaction: (commentId: string, emoji: string) => Promise<CommentReaction[]>;
  onRemoveReaction: (commentId: string, emoji: string) => Promise<CommentReaction[]>;
  onLoadMoreReplies?: (commentId: string, page: number) => Promise<Comment[]>;
  onUserClick?: (userId: string) => void;
  loading?: boolean;
  showResolved?: boolean;
}

export function CommentList({
  resourceType,
  resourceId,
  threads,
  currentUserId,
  onSearchMentions,
  onCreateComment,
  onCreateReply,
  onUpdateComment,
  onDeleteComment,
  onResolveComment,
  onReopenComment,
  onAddReaction,
  onRemoveReaction,
  onLoadMoreReplies,
  onUserClick,
  loading = false,
  showResolved = false,
}: CommentListProps) {
  const [filter, setFilter] = useState<'all' | 'active' | 'resolved'>('active');

  const filteredThreads = threads.filter((t) => {
    if (filter === 'active') return t.rootComment.status !== 'resolved';
    if (filter === 'resolved') return t.rootComment.status === 'resolved';
    return true;
  });

  const activeCount = threads.filter((t) => t.rootComment.status !== 'resolved').length;
  const resolvedCount = threads.filter((t) => t.rootComment.status === 'resolved').length;

  if (loading) {
    return (
      <Box textAlign="center" padding="xl">
        <Spinner size="large" />
        <Box margin={{ top: 's' }}>加载评论中...</Box>
      </Box>
    );
  }

  return (
    <SpaceBetween size="l">
      {/* 新评论输入 */}
      <CommentInput
        resourceType={resourceType}
        resourceId={resourceId}
        onSubmit={async (content, mentions, position) => {
          await onCreateComment(content, mentions, position);
        }}
        onSearchMentions={onSearchMentions}
        placeholder="添加评论..."
      />

      {/* 过滤器 */}
      {showResolved && (
        <SpaceBetween direction="horizontal" size="xs">
          <Button
            variant={filter === 'active' ? 'primary' : 'normal'}
            onClick={() => setFilter('active')}
          >
            进行中 ({activeCount})
          </Button>
          <Button
            variant={filter === 'resolved' ? 'primary' : 'normal'}
            onClick={() => setFilter('resolved')}
          >
            已解决 ({resolvedCount})
          </Button>
          <Button
            variant={filter === 'all' ? 'primary' : 'normal'}
            onClick={() => setFilter('all')}
          >
            全部
          </Button>
        </SpaceBetween>
      )}

      {/* 评论列表 */}
      {filteredThreads.length === 0 ? (
        <Box textAlign="center" padding="l" color="text-body-secondary">
          {filter === 'resolved'
            ? '暂无已解决的评论'
            : filter === 'active'
            ? '暂无进行中的评论'
            : '暂无评论，快来添加第一条评论吧'}
        </Box>
      ) : (
        <SpaceBetween size="l">
          {filteredThreads.map((thread) => (
            <CommentThread
              key={thread.rootComment.id}
              thread={thread}
              resourceType={resourceType}
              resourceId={resourceId}
              currentUserId={currentUserId}
              onSearchMentions={onSearchMentions}
              onCreateReply={onCreateReply}
              onUpdateComment={onUpdateComment}
              onDeleteComment={onDeleteComment}
              onResolveComment={onResolveComment}
              onReopenComment={onReopenComment}
              onAddReaction={onAddReaction}
              onRemoveReaction={onRemoveReaction}
              onLoadMoreReplies={onLoadMoreReplies}
              onUserClick={onUserClick}
            />
          ))}
        </SpaceBetween>
      )}
    </SpaceBetween>
  );
}
