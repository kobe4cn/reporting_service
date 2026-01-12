/**
 * 评论输入框组件
 * 支持 @提及、表情反应和附件
 */

import React, { useState, useCallback, useRef, useEffect } from 'react';
import {
  SpaceBetween,
  Box,
  Button,
  Textarea,
  FormField,
  Popover,
  Grid,
} from '@cloudscape-design/components';
import MentionPicker, {
  MentionableUser,
  useMentionInput,
} from './MentionPicker';
import type { CommentPosition, ShareableResourceType } from '@/services/collaboration.service';

// 常用表情列表
const COMMON_EMOJIS = ['👍', '👎', '❤️', '😀', '😮', '🎉', '🤔', '👀'];

export interface CommentInputProps {
  /** 资源类型 */
  resourceType: ShareableResourceType;
  /** 资源 ID */
  resourceId: string;
  /** 父评论 ID（用于回复） */
  parentId?: string;
  /** 提交评论回调 */
  onSubmit: (content: string, mentions: Array<{ userId: string; startIndex: number; endIndex: number }>, position?: CommentPosition) => Promise<void>;
  /** 取消回调 */
  onCancel?: () => void;
  /** 搜索可提及用户 */
  onSearchMentions: (query: string) => Promise<MentionableUser[]>;
  /** 评论位置（用于在特定位置添加评论） */
  position?: CommentPosition;
  /** 占位文本 */
  placeholder?: string;
  /** 初始内容 */
  initialContent?: string;
  /** 是否自动聚焦 */
  autoFocus?: boolean;
  /** 是否显示取消按钮 */
  showCancel?: boolean;
  /** 是否紧凑模式 */
  compact?: boolean;
}

/**
 * 评论输入框组件
 */
export default function CommentInput({
  resourceType: _resourceType,
  resourceId: _resourceId,
  parentId,
  onSubmit,
  onCancel,
  onSearchMentions,
  position,
  placeholder = '添加评论...',
  initialContent = '',
  autoFocus = false,
  showCancel = false,
  compact = false,
}: CommentInputProps) {
  const [content, setContent] = useState(initialContent);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [isFocused, setIsFocused] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);

  // 提及输入处理
  const {
    mentionPickerVisible,
    mentionQuery,
    mentionPosition,
    handleTextChange,
    handleMentionSelect,
    closeMentionPicker,
  } = useMentionInput({ onSearch: onSearchMentions });

  // 自动聚焦
  useEffect(() => {
    if (autoFocus && textareaRef.current) {
      textareaRef.current.focus();
    }
  }, [autoFocus]);

  // 处理内容变化
  const handleContentChange = useCallback(
    (value: string) => {
      setContent(value);
      setError(null);

      // 获取光标位置
      const cursorPosition = textareaRef.current?.selectionStart ?? value.length;
      if (containerRef.current) {
        handleTextChange(value, cursorPosition, containerRef.current);
      }
    },
    [handleTextChange]
  );

  // 处理提及选择
  const handleSelectMention = useCallback(
    (user: MentionableUser) => {
      const { newText, newCursorPosition } = handleMentionSelect(user);
      setContent(newText);

      // 设置光标位置
      setTimeout(() => {
        if (textareaRef.current) {
          textareaRef.current.focus();
          textareaRef.current.setSelectionRange(newCursorPosition, newCursorPosition);
        }
      }, 0);
    },
    [handleMentionSelect]
  );

  // 插入表情
  const handleInsertEmoji = useCallback((emoji: string) => {
    const cursorPosition = textareaRef.current?.selectionStart ?? content.length;
    const newContent = content.slice(0, cursorPosition) + emoji + content.slice(cursorPosition);
    setContent(newContent);

    // 设置光标位置
    setTimeout(() => {
      if (textareaRef.current) {
        const newPosition = cursorPosition + emoji.length;
        textareaRef.current.focus();
        textareaRef.current.setSelectionRange(newPosition, newPosition);
      }
    }, 0);
  }, [content]);

  // 提交评论
  const handleSubmit = useCallback(async () => {
    const trimmedContent = content.trim();
    if (!trimmedContent) {
      setError('请输入评论内容');
      return;
    }

    setIsSubmitting(true);
    setError(null);

    try {
      // 解析提及
      const mentionRegex = /@\[([^\]]+)\]\(([^)]+)\)/g;
      const mentions: Array<{ userId: string; startIndex: number; endIndex: number }> = [];
      let match;
      while ((match = mentionRegex.exec(trimmedContent)) !== null) {
        mentions.push({
          userId: match[2],
          startIndex: match.index,
          endIndex: match.index + match[0].length,
        });
      }

      await onSubmit(trimmedContent, mentions, position);
      setContent('');
    } catch (err) {
      setError(err instanceof Error ? err.message : '发送评论失败');
    } finally {
      setIsSubmitting(false);
    }
  }, [content, onSubmit, position]);

  // 处理键盘事件
  const handleKeyDown = useCallback(
    (e: React.KeyboardEvent) => {
      // Ctrl/Cmd + Enter 提交
      if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
        e.preventDefault();
        handleSubmit();
      }
      // Escape 取消
      if (e.key === 'Escape' && onCancel) {
        e.preventDefault();
        onCancel();
      }
    },
    [handleSubmit, onCancel]
  );

  // 是否显示完整工具栏
  const showToolbar = isFocused || content.length > 0 || !compact;

  return (
    <div ref={containerRef} style={{ position: 'relative' }}>
      <SpaceBetween size="xs">
        <FormField errorText={error}>
          <Textarea
            ref={textareaRef}
            value={content}
            onChange={({ detail }) => handleContentChange(detail.value)}
            onFocus={() => setIsFocused(true)}
            onBlur={() => setTimeout(() => setIsFocused(false), 200)}
            onKeyDown={(e) => handleKeyDown(e as unknown as React.KeyboardEvent)}
            placeholder={placeholder}
            rows={compact && !isFocused ? 1 : 3}
            disabled={isSubmitting}
          />
        </FormField>

        {showToolbar && (
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              {/* 表情选择器 */}
              <Popover
                dismissButton={false}
                position="bottom"
                size="small"
                triggerType="custom"
                content={
                  <div style={{ padding: '8px' }}>
                    <Grid gridDefinition={[
                      { colspan: 3 },
                      { colspan: 3 },
                      { colspan: 3 },
                      { colspan: 3 },
                    ]}>
                      {COMMON_EMOJIS.map((emoji) => (
                        <Button
                          key={emoji}
                          variant="icon"
                          onClick={() => handleInsertEmoji(emoji)}
                        >
                          {emoji}
                        </Button>
                      ))}
                    </Grid>
                  </div>
                }
              >
                <Button variant="icon" iconName="status-positive" ariaLabel="添加表情" />
              </Popover>

              {/* 提及按钮 */}
              <Button
                variant="icon"
                iconName="user-profile"
                ariaLabel="提及用户"
                onClick={() => {
                  if (textareaRef.current) {
                    const cursorPosition = textareaRef.current.selectionStart ?? content.length;
                    const newContent = content.slice(0, cursorPosition) + '@' + content.slice(cursorPosition);
                    setContent(newContent);
                    textareaRef.current.focus();
                    handleContentChange(newContent);
                  }
                }}
              />

              {/* 分隔 */}
              <Box margin={{ left: 's' }} />

              {/* 取消按钮 */}
              {showCancel && onCancel && (
                <Button onClick={onCancel} disabled={isSubmitting}>
                  取消
                </Button>
              )}

              {/* 提交按钮 */}
              <Button
                variant="primary"
                onClick={handleSubmit}
                loading={isSubmitting}
                disabled={!content.trim()}
              >
                {parentId ? '回复' : '发送'}
              </Button>
            </SpaceBetween>
          </Box>
        )}

        {!showToolbar && (
          <Box variant="small" color="text-body-secondary">
            点击输入评论，支持 @提及 用户
          </Box>
        )}
      </SpaceBetween>

      {/* 提及选择器 */}
      <MentionPicker
        query={mentionQuery}
        onSearch={onSearchMentions}
        onSelect={handleSelectMention}
        onCancel={closeMentionPicker}
        position={mentionPosition}
        visible={mentionPickerVisible}
      />
    </div>
  );
}

// 简化版内联评论输入
export interface InlineCommentInputProps {
  onSubmit: (content: string) => Promise<void>;
  onCancel?: () => void;
  placeholder?: string;
}

export function InlineCommentInput({ onSubmit, onCancel, placeholder = '回复...' }: InlineCommentInputProps) {
  const [content, setContent] = useState('');
  const [isSubmitting, setIsSubmitting] = useState(false);

  const handleSubmit = useCallback(async () => {
    if (!content.trim()) return;
    setIsSubmitting(true);
    try {
      await onSubmit(content.trim());
      setContent('');
    } finally {
      setIsSubmitting(false);
    }
  }, [content, onSubmit]);

  return (
    <SpaceBetween direction="horizontal" size="xs">
      <div style={{ flex: 1 }}>
        <Textarea
          value={content}
          onChange={({ detail }) => setContent(detail.value)}
          placeholder={placeholder}
          rows={1}
          disabled={isSubmitting}
        />
      </div>
      <Button
        variant="primary"
        onClick={handleSubmit}
        loading={isSubmitting}
        disabled={!content.trim()}
        iconName="send"
      />
      {onCancel && (
        <Button onClick={onCancel} variant="icon" iconName="close" />
      )}
    </SpaceBetween>
  );
}
