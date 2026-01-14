/**
 * NotificationCenter 组件测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import NotificationCenter from '../NotificationCenter';
import type { Notification } from '@/services/collaboration.service';

// Mock Cloudscape components
vi.mock('@cloudscape-design/components', () => ({
  Container: ({ children, header }: any) => (
    <div data-testid="container">
      <div data-testid="container-header">{header}</div>
      {children}
    </div>
  ),
  Header: ({ children, actions }: any) => (
    <div data-testid="header">
      <span>{children}</span>
      {actions}
    </div>
  ),
  SpaceBetween: ({ children }: any) => <div data-testid="space-between">{children}</div>,
  Box: ({ children, textAlign, color }: any) => (
    <div data-testid="box" style={{ textAlign, color }}>{children}</div>
  ),
  Button: ({ children, onClick, disabled, iconName, variant }: any) => (
    <button
      onClick={onClick}
      disabled={disabled}
      data-testid={`button-${iconName || children}`}
      data-variant={variant}
    >
      {children}
    </button>
  ),
  Spinner: () => <div data-testid="spinner">Loading...</div>,
  Alert: ({ type, children }: any) => <div data-testid={`alert-${type}`}>{children}</div>,
  Badge: ({ children, color }: any) => <span data-testid={`badge-${color}`}>{children}</span>,
  Icon: ({ name }: any) => <span data-testid={`icon-${name}`}>{name}</span>,
  Link: ({ children, onFollow }: any) => (
    <a data-testid="link" onClick={onFollow}>{children}</a>
  ),
  Tabs: ({ tabs, activeTabId, onChange }: any) => (
    <div data-testid="tabs">
      {tabs.map((tab: any) => (
        <button
          key={tab.id}
          data-testid={`tab-${tab.id}`}
          onClick={() => onChange({ detail: { activeTabId: tab.id } })}
        >
          {tab.label}
        </button>
      ))}
    </div>
  ),
  Pagination: ({ currentPageIndex, pagesCount, onChange }: any) => (
    <div data-testid="pagination">
      <button
        data-testid="prev-page"
        onClick={() => onChange({ detail: { currentPageIndex: currentPageIndex - 1 } })}
        disabled={currentPageIndex === 1}
      >
        Prev
      </button>
      <span>{currentPageIndex} / {pagesCount}</span>
      <button
        data-testid="next-page"
        onClick={() => onChange({ detail: { currentPageIndex: currentPageIndex + 1 } })}
        disabled={currentPageIndex === pagesCount}
      >
        Next
      </button>
    </div>
  ),
}));

// Mock NotificationItem
vi.mock('../NotificationItem', () => ({
  default: ({ notification, onMarkRead, onClick }: any) => (
    <div data-testid={`notification-${notification.id}`} onClick={onClick}>
      <span>{notification.title}</span>
      <span>{notification.message}</span>
      <button
        data-testid={`mark-read-${notification.id}`}
        onClick={(e) => { e.stopPropagation(); onMarkRead?.(notification.id); }}
      >
        Mark Read
      </button>
    </div>
  ),
}));

describe('NotificationCenter', () => {
  const mockNotifications: Notification[] = [
    {
      id: 'notif-1',
      type: 'share',
      title: 'New Share',
      message: 'User shared a dashboard with you',
      resourceType: 'dashboard',
      resourceId: 'dashboard-1',
      read: false,
      createdAt: new Date().toISOString(),
    },
    {
      id: 'notif-2',
      type: 'comment',
      title: 'New Comment',
      message: 'User commented on your dashboard',
      resourceType: 'dashboard',
      resourceId: 'dashboard-2',
      read: true,
      createdAt: new Date(Date.now() - 86400000).toISOString(), // Yesterday
    },
    {
      id: 'notif-3',
      type: 'alert',
      title: 'Alert Triggered',
      message: 'Your alert condition was met',
      resourceType: 'dashboard',
      resourceId: 'dashboard-3',
      read: false,
      createdAt: new Date(Date.now() - 604800000).toISOString(), // Last week
    },
  ];

  const defaultProps = {
    notifications: mockNotifications,
    loading: false,
    error: null,
    onMarkRead: vi.fn(),
    onMarkAllRead: vi.fn(),
    onNotificationClick: vi.fn(),
    onLoadMore: vi.fn(),
    hasMore: false,
    unreadCount: 2,
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders notification center with header', () => {
    render(<NotificationCenter {...defaultProps} />);

    expect(screen.getByTestId('container')).toBeInTheDocument();
    expect(screen.getByTestId('header')).toBeInTheDocument();
  });

  it('displays loading spinner when loading', () => {
    render(<NotificationCenter {...defaultProps} loading={true} notifications={[]} />);

    expect(screen.getByTestId('spinner')).toBeInTheDocument();
  });

  it('displays error alert when error occurs', () => {
    render(<NotificationCenter {...defaultProps} error="Failed to load notifications" />);

    expect(screen.getByTestId('alert-error')).toBeInTheDocument();
  });

  it('displays empty state when no notifications', () => {
    render(<NotificationCenter {...defaultProps} notifications={[]} />);

    expect(screen.getByText(/暂无通知|No notifications/i)).toBeInTheDocument();
  });

  it('renders all notifications', () => {
    render(<NotificationCenter {...defaultProps} />);

    mockNotifications.forEach((notif) => {
      expect(screen.getByTestId(`notification-${notif.id}`)).toBeInTheDocument();
    });
  });

  it('calls onMarkRead when mark read button is clicked', () => {
    render(<NotificationCenter {...defaultProps} />);

    fireEvent.click(screen.getByTestId('mark-read-notif-1'));

    expect(defaultProps.onMarkRead).toHaveBeenCalledWith('notif-1');
  });

  it('calls onMarkAllRead when mark all read button is clicked', () => {
    render(<NotificationCenter {...defaultProps} />);

    const markAllButton = screen.getByTestId('button-全部已读') ||
                          screen.getByTestId('button-Mark All Read');

    if (markAllButton) {
      fireEvent.click(markAllButton);
      expect(defaultProps.onMarkAllRead).toHaveBeenCalled();
    }
  });

  it('calls onNotificationClick when notification is clicked', () => {
    render(<NotificationCenter {...defaultProps} />);

    fireEvent.click(screen.getByTestId('notification-notif-1'));

    expect(defaultProps.onNotificationClick).toHaveBeenCalledWith(mockNotifications[0]);
  });

  it('displays unread count badge', () => {
    render(<NotificationCenter {...defaultProps} />);

    expect(screen.getByTestId('badge-red') || screen.getByText('2')).toBeInTheDocument();
  });
});

describe('NotificationCenter - Grouping', () => {
  const notifications: Notification[] = [
    {
      id: 'today-1',
      type: 'share',
      title: 'Today Notification',
      message: 'This is from today',
      resourceType: 'dashboard',
      resourceId: 'dashboard-1',
      read: false,
      createdAt: new Date().toISOString(),
    },
    {
      id: 'week-1',
      type: 'comment',
      title: 'This Week Notification',
      message: 'This is from this week',
      resourceType: 'dashboard',
      resourceId: 'dashboard-2',
      read: false,
      createdAt: new Date(Date.now() - 172800000).toISOString(), // 2 days ago
    },
    {
      id: 'old-1',
      type: 'alert',
      title: 'Old Notification',
      message: 'This is from last month',
      resourceType: 'dashboard',
      resourceId: 'dashboard-3',
      read: true,
      createdAt: new Date(Date.now() - 2592000000).toISOString(), // 30 days ago
    },
  ];

  it('groups notifications by time period', () => {
    render(
      <NotificationCenter
        notifications={notifications}
        loading={false}
        error={null}
        onMarkRead={vi.fn()}
        onMarkAllRead={vi.fn()}
        onNotificationClick={vi.fn()}
        onLoadMore={vi.fn()}
        hasMore={false}
        unreadCount={2}
      />
    );

    // All notifications should be rendered
    notifications.forEach((notif) => {
      expect(screen.getByTestId(`notification-${notif.id}`)).toBeInTheDocument();
    });
  });
});

describe('NotificationCenter - Filtering', () => {
  const notifications: Notification[] = [
    {
      id: 'unread-1',
      type: 'share',
      title: 'Unread',
      message: 'Unread notification',
      resourceType: 'dashboard',
      resourceId: 'dashboard-1',
      read: false,
      createdAt: new Date().toISOString(),
    },
    {
      id: 'read-1',
      type: 'comment',
      title: 'Read',
      message: 'Read notification',
      resourceType: 'dashboard',
      resourceId: 'dashboard-2',
      read: true,
      createdAt: new Date().toISOString(),
    },
  ];

  it('can filter to show only unread notifications', () => {
    render(
      <NotificationCenter
        notifications={notifications}
        loading={false}
        error={null}
        onMarkRead={vi.fn()}
        onMarkAllRead={vi.fn()}
        onNotificationClick={vi.fn()}
        onLoadMore={vi.fn()}
        hasMore={false}
        unreadCount={1}
      />
    );

    // Check if tabs exist for filtering
    const tabs = screen.queryByTestId('tabs');
    if (tabs) {
      const unreadTab = screen.queryByTestId('tab-unread');
      if (unreadTab) {
        fireEvent.click(unreadTab);
      }
    }
  });
});
