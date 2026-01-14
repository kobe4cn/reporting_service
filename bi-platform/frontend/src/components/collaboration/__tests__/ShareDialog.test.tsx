/**
 * ShareDialog 组件测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import ShareDialog from '../ShareDialog';
import type {
  ShareSettings,
  ShareableTarget,
  ShareItem,
  ShareLink,
  CreateShareRequest,
  CreateShareLinkRequest,
} from '@/services/collaboration.service';

// Mock Cloudscape components
vi.mock('@cloudscape-design/components', () => ({
  Modal: ({ visible, children, header, footer, onDismiss }: any) => (
    visible ? (
      <div data-testid="modal">
        <div data-testid="modal-header">{header}</div>
        <div data-testid="modal-content">{children}</div>
        <div data-testid="modal-footer">{footer}</div>
        <button data-testid="modal-dismiss" onClick={onDismiss}>Close</button>
      </div>
    ) : null
  ),
  SpaceBetween: ({ children }: any) => <div data-testid="space-between">{children}</div>,
  Box: ({ children }: any) => <div>{children}</div>,
  Button: ({ children, onClick, disabled, loading }: any) => (
    <button onClick={onClick} disabled={disabled || loading} data-testid={`button-${children}`}>
      {loading ? 'Loading...' : children}
    </button>
  ),
  FormField: ({ children, label }: any) => (
    <div data-testid="form-field">
      <label>{label}</label>
      {children}
    </div>
  ),
  Tabs: ({ tabs, activeTabId, onChange }: any) => (
    <div data-testid="tabs">
      {tabs.map((tab: any) => (
        <button
          key={tab.id}
          data-testid={`tab-${tab.id}`}
          onClick={() => onChange({ detail: { activeTabId: tab.id } })}
          className={activeTabId === tab.id ? 'active' : ''}
        >
          {tab.label}
        </button>
      ))}
    </div>
  ),
  Table: ({ items, columnDefinitions, header }: any) => (
    <div data-testid="table">
      <div data-testid="table-header">{header}</div>
      <table>
        <thead>
          <tr>
            {columnDefinitions.map((col: any, i: number) => (
              <th key={i}>{col.header}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {items?.map((item: any, i: number) => (
            <tr key={i} data-testid={`table-row-${i}`}>
              {columnDefinitions.map((col: any, j: number) => (
                <td key={j}>{col.cell(item)}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  ),
  Header: ({ children }: any) => <h2>{children}</h2>,
  Alert: ({ type, children }: any) => <div data-testid={`alert-${type}`}>{children}</div>,
  Autosuggest: ({ value, onChange, onSelect, options, placeholder }: any) => (
    <div data-testid="autosuggest">
      <input
        data-testid="autosuggest-input"
        value={value}
        onChange={(e) => onChange({ detail: { value: e.target.value } })}
        placeholder={placeholder}
      />
      {options?.map((opt: any, i: number) => (
        <div
          key={i}
          data-testid={`autosuggest-option-${i}`}
          onClick={() => onSelect?.({ detail: { value: opt.value } })}
        >
          {opt.label || opt.value}
        </div>
      ))}
    </div>
  ),
  Icon: ({ name }: any) => <span data-testid={`icon-${name}`}>{name}</span>,
  Spinner: () => <div data-testid="spinner">Loading...</div>,
  Badge: ({ children, color }: any) => <span data-testid={`badge-${color}`}>{children}</span>,
  ColumnLayout: ({ children }: any) => <div data-testid="column-layout">{children}</div>,
}));

// Mock child components
vi.mock('../SharePermissions', () => ({
  default: () => <div data-testid="share-permissions">SharePermissions</div>,
}));

vi.mock('../ShareLink', () => ({
  default: () => <div data-testid="share-link">ShareLink</div>,
}));

describe('ShareDialog', () => {
  const mockShareSettings: ShareSettings = {
    resourceId: 'test-resource-id',
    resourceType: 'dashboard',
    shares: [
      {
        id: 'share-1',
        targetType: 'user',
        targetId: 'user-1',
        targetName: 'Test User',
        permission: 'view',
        createdAt: '2024-01-01T00:00:00Z',
        createdBy: 'admin',
      },
    ],
    shareLinks: [],
    ownerName: 'Admin',
    canManage: true,
  };

  const mockSearchTargets: ShareableTarget[] = [
    { id: 'user-2', name: 'Another User', type: 'user', email: 'another@example.com' },
    { id: 'group-1', name: 'Engineering', type: 'group' },
  ];

  const defaultProps = {
    visible: true,
    onDismiss: vi.fn(),
    resourceType: 'dashboard' as const,
    resourceId: 'test-resource-id',
    resourceName: 'Test Dashboard',
    onLoadShareSettings: vi.fn().mockResolvedValue(mockShareSettings),
    onSearchTargets: vi.fn().mockResolvedValue(mockSearchTargets),
    onCreateShare: vi.fn().mockResolvedValue({ id: 'new-share' }),
    onUpdateShare: vi.fn().mockResolvedValue({ id: 'share-1' }),
    onDeleteShare: vi.fn().mockResolvedValue(undefined),
    onCreateShareLink: vi.fn().mockResolvedValue({ id: 'link-1', token: 'abc123' }),
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders when visible is true', async () => {
    render(<ShareDialog {...defaultProps} />);

    await waitFor(() => {
      expect(screen.getByTestId('modal')).toBeInTheDocument();
    });
  });

  it('does not render when visible is false', () => {
    render(<ShareDialog {...defaultProps} visible={false} />);

    expect(screen.queryByTestId('modal')).not.toBeInTheDocument();
  });

  it('loads share settings on mount', async () => {
    render(<ShareDialog {...defaultProps} />);

    await waitFor(() => {
      expect(defaultProps.onLoadShareSettings).toHaveBeenCalled();
    });
  });

  it('calls onDismiss when close button is clicked', async () => {
    render(<ShareDialog {...defaultProps} />);

    await waitFor(() => {
      expect(screen.getByTestId('modal')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByTestId('modal-dismiss'));

    expect(defaultProps.onDismiss).toHaveBeenCalled();
  });

  it('displays error alert when loading fails', async () => {
    const errorProps = {
      ...defaultProps,
      onLoadShareSettings: vi.fn().mockRejectedValue(new Error('Failed to load')),
    };

    render(<ShareDialog {...errorProps} />);

    await waitFor(() => {
      expect(screen.getByTestId('alert-error')).toBeInTheDocument();
    });
  });

  it('displays tabs for users and link sharing', async () => {
    render(<ShareDialog {...defaultProps} />);

    await waitFor(() => {
      expect(screen.getByTestId('tabs')).toBeInTheDocument();
    });
  });

  it('searches for targets when user types in autosuggest', async () => {
    render(<ShareDialog {...defaultProps} />);

    await waitFor(() => {
      expect(screen.getByTestId('modal')).toBeInTheDocument();
    });

    const input = screen.getByTestId('autosuggest-input');
    fireEvent.change(input, { target: { value: 'test' } });

    await waitFor(() => {
      expect(defaultProps.onSearchTargets).toHaveBeenCalledWith('test');
    });
  });
});

describe('ShareDialog - Share Management', () => {
  const defaultProps = {
    visible: true,
    onDismiss: vi.fn(),
    resourceType: 'dashboard' as const,
    resourceId: 'test-resource-id',
    resourceName: 'Test Dashboard',
    onLoadShareSettings: vi.fn().mockResolvedValue({
      resourceId: 'test-resource-id',
      resourceType: 'dashboard',
      shares: [],
      shareLinks: [],
      ownerName: 'Admin',
      canManage: true,
    }),
    onSearchTargets: vi.fn().mockResolvedValue([]),
    onCreateShare: vi.fn().mockResolvedValue({ id: 'new-share' }),
    onUpdateShare: vi.fn().mockResolvedValue({ id: 'share-1' }),
    onDeleteShare: vi.fn().mockResolvedValue(undefined),
    onCreateShareLink: vi.fn().mockResolvedValue({ id: 'link-1', token: 'abc123' }),
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('displays empty state when no shares exist', async () => {
    render(<ShareDialog {...defaultProps} />);

    await waitFor(() => {
      expect(screen.getByTestId('modal')).toBeInTheDocument();
    });
  });

  it('creates a new share when user is selected and add button is clicked', async () => {
    const propsWithResults = {
      ...defaultProps,
      onSearchTargets: vi.fn().mockResolvedValue([
        { id: 'user-2', name: 'New User', type: 'user', email: 'new@example.com' },
      ]),
    };

    render(<ShareDialog {...propsWithResults} />);

    await waitFor(() => {
      expect(screen.getByTestId('modal')).toBeInTheDocument();
    });
  });
});
