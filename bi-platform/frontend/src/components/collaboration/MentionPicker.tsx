/**
 * @提及选择器组件
 * 用于在评论中选择 @提及的用户
 */

import React, { useState, useCallback, useEffect, useRef } from 'react';
import {
  Box,
  Icon,
  Spinner,
} from '@cloudscape-design/components';

// 可提及的用户类型
export interface MentionableUser {
  id: string;
  name: string;
  email: string;
  avatarUrl?: string;
}

export interface MentionPickerProps {
  /** 搜索查询 */
  query: string;
  /** 搜索用户回调 */
  onSearch: (query: string) => Promise<MentionableUser[]>;
  /** 选择用户回调 */
  onSelect: (user: MentionableUser) => void;
  /** 取消回调 */
  onCancel: () => void;
  /** 位置（相对于触发位置） */
  position?: { top: number; left: number };
  /** 是否显示 */
  visible: boolean;
}

/**
 * @提及选择器
 * 在输入 @ 后显示，支持搜索和选择用户
 */
export default function MentionPicker({
  query,
  onSearch,
  onSelect,
  onCancel,
  position,
  visible,
}: MentionPickerProps) {
  const [users, setUsers] = useState<MentionableUser[]>([]);
  const [loading, setLoading] = useState(false);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const containerRef = useRef<HTMLDivElement>(null);

  // 搜索用户
  useEffect(() => {
    if (!visible) {
      setUsers([]);
      setSelectedIndex(0);
      return;
    }

    const search = async () => {
      setLoading(true);
      try {
        const results = await onSearch(query);
        setUsers(results);
        setSelectedIndex(0);
      } catch (err) {
        console.error('搜索用户失败:', err);
        setUsers([]);
      } finally {
        setLoading(false);
      }
    };

    const debounce = setTimeout(search, 200);
    return () => clearTimeout(debounce);
  }, [query, visible, onSearch]);

  // 键盘导航
  useEffect(() => {
    if (!visible) return;

    const handleKeyDown = (e: KeyboardEvent) => {
      switch (e.key) {
        case 'ArrowUp':
          e.preventDefault();
          setSelectedIndex((prev) => (prev > 0 ? prev - 1 : users.length - 1));
          break;
        case 'ArrowDown':
          e.preventDefault();
          setSelectedIndex((prev) => (prev < users.length - 1 ? prev + 1 : 0));
          break;
        case 'Enter':
          e.preventDefault();
          if (users[selectedIndex]) {
            onSelect(users[selectedIndex]);
          }
          break;
        case 'Escape':
          e.preventDefault();
          onCancel();
          break;
      }
    };

    document.addEventListener('keydown', handleKeyDown);
    return () => document.removeEventListener('keydown', handleKeyDown);
  }, [visible, users, selectedIndex, onSelect, onCancel]);

  // 点击外部关闭
  useEffect(() => {
    if (!visible) return;

    const handleClickOutside = (e: MouseEvent) => {
      if (containerRef.current && !containerRef.current.contains(e.target as Node)) {
        onCancel();
      }
    };

    document.addEventListener('mousedown', handleClickOutside);
    return () => document.removeEventListener('mousedown', handleClickOutside);
  }, [visible, onCancel]);

  if (!visible) return null;

  return (
    <div
      ref={containerRef}
      style={{
        position: 'absolute',
        top: position?.top ?? 0,
        left: position?.left ?? 0,
        zIndex: 1000,
        backgroundColor: 'var(--color-background-container-content)',
        border: '1px solid var(--color-border-divider-default)',
        borderRadius: '8px',
        boxShadow: '0 4px 20px rgba(0, 0, 0, 0.15)',
        minWidth: '250px',
        maxWidth: '350px',
        maxHeight: '300px',
        overflow: 'auto',
      }}
    >
      {loading ? (
        <Box padding="m" textAlign="center">
          <Spinner />
        </Box>
      ) : users.length === 0 ? (
        <Box padding="m" textAlign="center" color="text-body-secondary">
          {query ? '未找到匹配的用户' : '输入名称搜索用户'}
        </Box>
      ) : (
        <div>
          {users.map((user, index) => (
            <MentionUserItem
              key={user.id}
              user={user}
              isSelected={index === selectedIndex}
              onClick={() => onSelect(user)}
              onMouseEnter={() => setSelectedIndex(index)}
            />
          ))}
        </div>
      )}
    </div>
  );
}

// 用户项组件
interface MentionUserItemProps {
  user: MentionableUser;
  isSelected: boolean;
  onClick: () => void;
  onMouseEnter: () => void;
}

function MentionUserItem({ user, isSelected, onClick, onMouseEnter }: MentionUserItemProps) {
  return (
    <div
      onClick={onClick}
      onMouseEnter={onMouseEnter}
      style={{
        padding: '8px 12px',
        cursor: 'pointer',
        backgroundColor: isSelected
          ? 'var(--color-background-item-selected)'
          : 'transparent',
        display: 'flex',
        alignItems: 'center',
        gap: '10px',
      }}
    >
      {user.avatarUrl ? (
        <img
          src={user.avatarUrl}
          alt={user.name}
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
          <Icon name="user-profile" />
        </div>
      )}
      <div style={{ flex: 1, overflow: 'hidden' }}>
        <Box fontWeight="bold" variant="span">
          {user.name}
        </Box>
        <Box variant="small" color="text-body-secondary">
          {user.email}
        </Box>
      </div>
    </div>
  );
}

// 辅助函数：解析文本中的 @提及
export function parseMentions(
  text: string
): Array<{ userId: string; userName: string; startIndex: number; endIndex: number }> {
  const mentionRegex = /@\[([^\]]+)\]\(([^)]+)\)/g;
  const mentions: Array<{
    userId: string;
    userName: string;
    startIndex: number;
    endIndex: number;
  }> = [];

  let match;
  while ((match = mentionRegex.exec(text)) !== null) {
    mentions.push({
      userName: match[1],
      userId: match[2],
      startIndex: match.index,
      endIndex: match.index + match[0].length,
    });
  }

  return mentions;
}

// 辅助函数：将提及格式化为 Markdown 样式
export function formatMention(user: MentionableUser): string {
  return `@[${user.name}](${user.id})`;
}

// 辅助函数：将提及格式化为纯文本显示
export function formatMentionDisplay(text: string): string {
  return text.replace(/@\[([^\]]+)\]\([^)]+\)/g, '@$1');
}

// 辅助函数：渲染带有提及高亮的文本
export function renderTextWithMentions(
  text: string,
  onMentionClick?: (userId: string) => void
): React.ReactNode {
  const parts: React.ReactNode[] = [];
  const mentionRegex = /@\[([^\]]+)\]\(([^)]+)\)/g;
  let lastIndex = 0;
  let match;

  while ((match = mentionRegex.exec(text)) !== null) {
    // 添加普通文本
    if (match.index > lastIndex) {
      parts.push(text.substring(lastIndex, match.index));
    }

    // 添加提及
    const userName = match[1];
    const userId = match[2];
    parts.push(
      <span
        key={`mention-${match.index}`}
        style={{
          color: 'var(--color-text-link-default)',
          cursor: onMentionClick ? 'pointer' : 'default',
          fontWeight: 500,
        }}
        onClick={() => onMentionClick?.(userId)}
      >
        @{userName}
      </span>
    );

    lastIndex = match.index + match[0].length;
  }

  // 添加剩余文本
  if (lastIndex < text.length) {
    parts.push(text.substring(lastIndex));
  }

  return parts;
}

// 提及输入 Hook
export interface UseMentionInputOptions {
  onSearch: (query: string) => Promise<MentionableUser[]>;
}

export interface UseMentionInputReturn {
  mentionPickerVisible: boolean;
  mentionQuery: string;
  mentionPosition: { top: number; left: number } | undefined;
  handleTextChange: (text: string, cursorPosition: number, inputElement: HTMLElement) => void;
  handleMentionSelect: (user: MentionableUser) => { newText: string; newCursorPosition: number };
  closeMentionPicker: () => void;
}

export function useMentionInput({ onSearch: _onSearch }: UseMentionInputOptions): UseMentionInputReturn {
  const [mentionPickerVisible, setMentionPickerVisible] = useState(false);
  const [mentionQuery, setMentionQuery] = useState('');
  const [mentionPosition, setMentionPosition] = useState<{ top: number; left: number }>();
  const [mentionStartIndex, setMentionStartIndex] = useState(-1);
  const [currentText, setCurrentText] = useState('');

  const handleTextChange = useCallback(
    (text: string, cursorPosition: number, inputElement: HTMLElement) => {
      setCurrentText(text);

      // 查找当前光标前最近的 @
      const textBeforeCursor = text.substring(0, cursorPosition);
      const lastAtIndex = textBeforeCursor.lastIndexOf('@');

      if (lastAtIndex !== -1) {
        const textAfterAt = textBeforeCursor.substring(lastAtIndex + 1);
        // 如果 @ 后面没有空格，说明正在输入提及
        if (!textAfterAt.includes(' ') && !textAfterAt.includes('\n')) {
          setMentionQuery(textAfterAt);
          setMentionStartIndex(lastAtIndex);
          setMentionPickerVisible(true);

          // 计算位置
          const rect = inputElement.getBoundingClientRect();
          setMentionPosition({
            top: rect.bottom + 5,
            left: rect.left,
          });
          return;
        }
      }

      setMentionPickerVisible(false);
      setMentionQuery('');
      setMentionStartIndex(-1);
    },
    []
  );

  const handleMentionSelect = useCallback(
    (user: MentionableUser) => {
      const mention = formatMention(user);
      const beforeMention = currentText.substring(0, mentionStartIndex);
      const afterMention = currentText.substring(mentionStartIndex + mentionQuery.length + 1);
      const newText = beforeMention + mention + ' ' + afterMention;
      const newCursorPosition = mentionStartIndex + mention.length + 1;

      setMentionPickerVisible(false);
      setMentionQuery('');
      setMentionStartIndex(-1);

      return { newText, newCursorPosition };
    },
    [currentText, mentionStartIndex, mentionQuery]
  );

  const closeMentionPicker = useCallback(() => {
    setMentionPickerVisible(false);
    setMentionQuery('');
    setMentionStartIndex(-1);
  }, []);

  return {
    mentionPickerVisible,
    mentionQuery,
    mentionPosition,
    handleTextChange,
    handleMentionSelect,
    closeMentionPicker,
  };
}
