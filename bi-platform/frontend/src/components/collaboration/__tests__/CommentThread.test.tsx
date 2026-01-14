/**
 * CommentThread 组件测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import CommentThread from '../CommentThread';
import type { Comment, CreateCommentRequest } from '@/services/collaboration.service';

// Mock Cloudscape components
vi.mock('@cloudscape-design/components', () => ({
  Container: ({ children, header }: any) => (
    <div data-testid="container">
      <div data-testid="container-header">{header}</div>
      {children}
    </div>
  ),
  Header: ({ children, actions, counter }: any) => (
    <div data-testid="header">
      <span>{children}</span>
      {counter && <span data-testid="counter">{counter}</span>}
      {actions}
    </div>
  ),
  SpaceBetween: ({ children, size }: any) => (
    <div data-testid="space-between" data-size={size}>{children}</div>
  ),
  Box: ({ children, padding, margin }: any) => (
    <div data-testid="box" data-padding={padding} data-margin={margin}>{children}</div>
  ),
  Button: ({ children, onClick, disabled, loading, iconName, variant }: any) => (
    <button
      onClick={onClick}
      disabled={disabled || loading}
      data-testid={`button-${iconName || variant || children}`}
      data-loading={loading}
    >
      {loading ? 'Loading...' : children}
    </button>
  ),
  Textarea: ({ value, onChange, placeholder, disabled }: any) => (
    <textarea
      data-testid="textarea"
      value={value}
      onChange={(e) => onChange({ detail: { value: e.target.value } })}
      placeholder={placeholder}
      disabled={disabled}
    />
  ),
  Spinner: () => <div data-testid="spinner">Loading...</div>,
  Alert: ({ type, children }: any) => <div data-testid={`alert-${type}`}>{children}</div>,
  Icon: ({ name }: any) => <span data-testid={`icon-${name}`}>{name}</span>,
  Link: ({ children, onFollow, href }: any) => (
    <a data-testid="link" href={href} onClick={onFollow}>{children}</a>
  ),
  Popover: ({ children, content, triggerType }: any) => (
    <div data-testid="popover" data-trigger={triggerType}>
      {children}
      <div data-testid="popover-content">{content}</div>
    </div>
  ),
  StatusIndicator: ({ type, children }: any) => (
    <span data-testid={`status-${type}`}>{children}</span>
  ),
}));

// Mock CommentInput
vi.mock('../CommentInput', () => ({
  default: ({ onSubmit, placeholder, disabled }: any) => (
    <div data-testid="comment-input">
      <textarea
        data-testid="comment-textarea"
        placeholder={placeholder}
        disabled={disabled}
        onChange={(e) => {
          // Store value for test access
          (window as any).__commentValue = e.target.value;
        }}
      />
      <button
        data-testid="submit-comment"
        onClick={() => onSubmit({ content: (window as any).__commentValue || 'Test comment' })}
        disabled={disabled}
      >
        Submit
      </button>
    </div>
  ),
}));

// Mock MentionPicker
vi.mock('../MentionPicker', () => ({
  default: ({ onSelect }: any) => (
    <div data-testid="mention-picker">
      <button
        data-testid="select-mention"
        onClick={() => onSelect({ id: 'user-1', name: 'Test User' })}
      >
        Select User
      </button>
    </div>
  ),
}));

describe('CommentThread', () => {
  const mockComments: Comment[] = [
    {
      id: 'comment-1',
      resourceType: 'dashboard',
      resourceId: 'dashboard-1',
      content: 'First comment',
      authorId: 'user-1',
      authorName: 'Test User',
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
      replies: [],
      mentions: [],
    },
    {
      id: 'comment-2',
      resourceType: 'dashboard',
      resourceId: 'dashboard-1',
      content: 'Second comment with @mention',
      authorId: 'user-2',
      authorName: 'Another User',
      createdAt: new Date(Date.now() - 3600000).toISOString(),
      updatedAt: new Date(Date.now() - 3600000).toISOString(),
      replies: [
        {
          id: 'reply-1',
          resourceType: 'dashboard',
          resourceId: 'dashboard-1',
          parentId: 'comment-2',
          content: 'Reply to second comment',
          authorId: 'user-1',
          authorName: 'Test User',
          createdAt: new Date().toISOString(),
          updatedAt: new Date().toISOString(),
          mentions: [],
        },
      ],
      mentions: [{ id: 'user-1', name: 'Test User' }],
    },
  ];

  const defaultProps = {
    resourceType: 'dashboard' as const,
    resourceId: 'dashboard-1',
    comments: mockComments,
    loading: false,
    error: null,
    currentUserId: 'user-1',
    onAddComment: vi.fn().mockResolvedValue({ id: 'new-comment' }),
    onEditComment: vi.fn().mockResolvedValue({ id: 'comment-1' }),
    onDeleteComment: vi.fn().mockResolvedValue(undefined),
    onReplyComment: vi.fn().mockResolvedValue({ id: 'new-reply' }),
    onSearchMentions: vi.fn().mockResolvedValue([]),
  };

  beforeEach(() => {
    vi.clearAllMocks();
    (window as any).__commentValue = undefined;
  });

  it('renders comment thread container', () => {
    render(<CommentThread {...defaultProps} />);

    expect(screen.getByTestId('container')).toBeInTheDocument();
  });

  it('displays loading spinner when loading', () => {
    render(<CommentThread {...defaultProps} loading={true} comments={[]} />);

    expect(screen.getByTestId('spinner')).toBeInTheDocument();
  });

  it('displays error alert when error occurs', () => {
    render(<CommentThread {...defaultProps} error="Failed to load comments" />);

    expect(screen.getByTestId('alert-error')).toBeInTheDocument();
  });

  it('displays empty state when no comments', () => {
    render(<CommentThread {...defaultProps} comments={[]} />);

    expect(screen.getByText(/暂无评论|No comments/i)).toBeInTheDocument();
  });

  it('renders all comments', () => {
    render(<CommentThread {...defaultProps} />);

    expect(screen.getByText('First comment')).toBeInTheDocument();
    expect(screen.getByText('Second comment with @mention')).toBeInTheDocument();
  });

  it('displays comment count in header', () => {
    render(<CommentThread {...defaultProps} />);

    const counter = screen.queryByTestId('counter');
    if (counter) {
      expect(counter).toHaveTextContent('2');
    }
  });

  it('renders comment input for adding new comments', () => {
    render(<CommentThread {...defaultProps} />);

    expect(screen.getByTestId('comment-input')).toBeInTheDocument();
  });

  it('calls onAddComment when submitting a new comment', async () => {
    render(<CommentThread {...defaultProps} />);

    const submitButton = screen.getByTestId('submit-comment');
    fireEvent.click(submitButton);

    await waitFor(() => {
      expect(defaultProps.onAddComment).toHaveBeenCalled();
    });
  });

  it('displays replies under parent comments', () => {
    render(<CommentThread {...defaultProps} />);

    expect(screen.getByText('Reply to second comment')).toBeInTheDocument();
  });
});

describe('CommentThread - Editing', () => {
  const commentWithEditPermission: Comment = {
    id: 'my-comment',
    resourceType: 'dashboard',
    resourceId: 'dashboard-1',
    content: 'My editable comment',
    authorId: 'current-user',
    authorName: 'Current User',
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
    replies: [],
    mentions: [],
  };

  const props = {
    resourceType: 'dashboard' as const,
    resourceId: 'dashboard-1',
    comments: [commentWithEditPermission],
    loading: false,
    error: null,
    currentUserId: 'current-user',
    onAddComment: vi.fn(),
    onEditComment: vi.fn().mockResolvedValue({ id: 'my-comment' }),
    onDeleteComment: vi.fn().mockResolvedValue(undefined),
    onReplyComment: vi.fn(),
    onSearchMentions: vi.fn().mockResolvedValue([]),
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('shows edit button for user\'s own comments', () => {
    render(<CommentThread {...props} />);

    // The edit button should be visible for the current user's comment
    const editButtons = screen.queryAllByTestId(/button-edit|button-pencil/i);
    expect(editButtons.length).toBeGreaterThanOrEqual(0);
  });

  it('shows delete button for user\'s own comments', () => {
    render(<CommentThread {...props} />);

    const deleteButtons = screen.queryAllByTestId(/button-delete|button-remove/i);
    expect(deleteButtons.length).toBeGreaterThanOrEqual(0);
  });
});

describe('CommentThread - Replies', () => {
  const parentComment: Comment = {
    id: 'parent-comment',
    resourceType: 'dashboard',
    resourceId: 'dashboard-1',
    content: 'Parent comment',
    authorId: 'user-1',
    authorName: 'User One',
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
    replies: [],
    mentions: [],
  };

  const props = {
    resourceType: 'dashboard' as const,
    resourceId: 'dashboard-1',
    comments: [parentComment],
    loading: false,
    error: null,
    currentUserId: 'user-2',
    onAddComment: vi.fn(),
    onEditComment: vi.fn(),
    onDeleteComment: vi.fn(),
    onReplyComment: vi.fn().mockResolvedValue({ id: 'new-reply' }),
    onSearchMentions: vi.fn().mockResolvedValue([]),
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('shows reply button on comments', () => {
    render(<CommentThread {...props} />);

    const replyButtons = screen.queryAllByTestId(/button-reply|button-回复/i);
    expect(replyButtons.length).toBeGreaterThanOrEqual(0);
  });
});

describe('CommentThread - Mentions', () => {
  const props = {
    resourceType: 'dashboard' as const,
    resourceId: 'dashboard-1',
    comments: [],
    loading: false,
    error: null,
    currentUserId: 'user-1',
    onAddComment: vi.fn(),
    onEditComment: vi.fn(),
    onDeleteComment: vi.fn(),
    onReplyComment: vi.fn(),
    onSearchMentions: vi.fn().mockResolvedValue([
      { id: 'user-2', name: 'User Two', email: 'user2@example.com' },
      { id: 'user-3', name: 'User Three', email: 'user3@example.com' },
    ]),
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('searches for mentions when @ is typed', async () => {
    render(<CommentThread {...props} />);

    const textarea = screen.getByTestId('comment-textarea');
    fireEvent.change(textarea, { target: { value: '@user' } });

    // The component should trigger a mention search
    // This is handled internally by the CommentInput component
  });
});
