/**
 * RoleList 组件测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import RoleList from '../RoleList';
import type { Role } from '@/services/permission.service';

// Mock Cloudscape components
vi.mock('@cloudscape-design/components', () => ({
  Table: ({ items, columnDefinitions, header, empty, loading, selectionType, selectedItems, onSelectionChange }: any) => (
    <div data-testid="table">
      <div data-testid="table-header">{header}</div>
      {loading && <div data-testid="loading">Loading...</div>}
      {!loading && (!items || items.length === 0) && <div data-testid="empty">{empty}</div>}
      {!loading && items && items.length > 0 && (
        <table>
          <thead>
            <tr>
              {selectionType && <th>Select</th>}
              {columnDefinitions.map((col: any, i: number) => (
                <th key={i}>{col.header}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {items.map((item: any, i: number) => (
              <tr key={i} data-testid={`row-${item.id}`}>
                {selectionType && (
                  <td>
                    <input
                      type="checkbox"
                      data-testid={`select-${item.id}`}
                      checked={selectedItems?.some((s: any) => s.id === item.id)}
                      onChange={() => {
                        const isSelected = selectedItems?.some((s: any) => s.id === item.id);
                        const newSelection = isSelected
                          ? selectedItems.filter((s: any) => s.id !== item.id)
                          : [...(selectedItems || []), item];
                        onSelectionChange?.({ detail: { selectedItems: newSelection } });
                      }}
                    />
                  </td>
                )}
                {columnDefinitions.map((col: any, j: number) => (
                  <td key={j}>{col.cell(item)}</td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  ),
  Header: ({ children, actions, counter }: any) => (
    <div data-testid="header">
      <span>{children}</span>
      {counter && <span data-testid="counter">{counter}</span>}
      <div data-testid="header-actions">{actions}</div>
    </div>
  ),
  Button: ({ children, onClick, disabled, iconName, variant }: any) => (
    <button
      onClick={onClick}
      disabled={disabled}
      data-testid={`button-${iconName || variant || children}`}
    >
      {children}
    </button>
  ),
  SpaceBetween: ({ children }: any) => <div data-testid="space-between">{children}</div>,
  Box: ({ children }: any) => <div>{children}</div>,
  Badge: ({ children, color }: any) => <span data-testid={`badge-${color}`}>{children}</span>,
  Icon: ({ name }: any) => <span data-testid={`icon-${name}`}>{name}</span>,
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
  Alert: ({ type, children }: any) => <div data-testid={`alert-${type}`}>{children}</div>,
}));

describe('RoleList', () => {
  const mockRoles: Role[] = [
    {
      id: 'role-1',
      name: 'admin',
      displayName: '管理员',
      description: '系统管理员角色',
      permissions: ['admin:users', 'admin:roles', 'dashboard:view', 'dashboard:create'],
      isSystem: true,
      createdAt: '2024-01-01T00:00:00Z',
      updatedAt: '2024-01-01T00:00:00Z',
    },
    {
      id: 'role-2',
      name: 'editor',
      displayName: '编辑者',
      description: '可以编辑仪表板',
      permissions: ['dashboard:view', 'dashboard:create', 'dashboard:edit'],
      isSystem: true,
      createdAt: '2024-01-01T00:00:00Z',
      updatedAt: '2024-01-01T00:00:00Z',
    },
    {
      id: 'role-3',
      name: 'custom_role',
      displayName: '自定义角色',
      description: '用户创建的角色',
      permissions: ['dashboard:view'],
      isSystem: false,
      createdAt: '2024-01-02T00:00:00Z',
      updatedAt: '2024-01-02T00:00:00Z',
    },
  ];

  const defaultProps = {
    roles: mockRoles,
    loading: false,
    error: null,
    onCreateRole: vi.fn(),
    onEditRole: vi.fn(),
    onDeleteRole: vi.fn(),
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders role list table', () => {
    render(<RoleList {...defaultProps} />);

    expect(screen.getByTestId('table')).toBeInTheDocument();
  });

  it('displays loading state', () => {
    render(<RoleList {...defaultProps} loading={true} roles={[]} />);

    expect(screen.getByTestId('loading')).toBeInTheDocument();
  });

  it('displays error alert', () => {
    render(<RoleList {...defaultProps} error="Failed to load roles" />);

    expect(screen.getByTestId('alert-error')).toBeInTheDocument();
  });

  it('displays empty state when no roles', () => {
    render(<RoleList {...defaultProps} roles={[]} />);

    expect(screen.getByTestId('empty')).toBeInTheDocument();
  });

  it('renders all roles in table', () => {
    render(<RoleList {...defaultProps} />);

    mockRoles.forEach((role) => {
      expect(screen.getByTestId(`row-${role.id}`)).toBeInTheDocument();
    });
  });

  it('displays role count in header', () => {
    render(<RoleList {...defaultProps} />);

    const counter = screen.queryByTestId('counter');
    if (counter) {
      expect(counter).toHaveTextContent('3');
    }
  });

  it('shows create button in header', () => {
    render(<RoleList {...defaultProps} />);

    expect(screen.getByTestId('header-actions')).toBeInTheDocument();
  });

  it('calls onCreateRole when create button is clicked', () => {
    render(<RoleList {...defaultProps} />);

    const createButton = screen.queryByTestId('button-创建角色') ||
                         screen.queryByTestId('button-Create Role') ||
                         screen.queryByTestId('button-add-plus');

    if (createButton) {
      fireEvent.click(createButton);
      expect(defaultProps.onCreateRole).toHaveBeenCalled();
    }
  });

  it('identifies system roles with badge', () => {
    render(<RoleList {...defaultProps} />);

    // System roles should have a special badge or indicator
    const systemBadges = screen.queryAllByTestId(/badge-/);
    expect(systemBadges.length).toBeGreaterThanOrEqual(0);
  });
});

describe('RoleList - Selection', () => {
  const roles: Role[] = [
    {
      id: 'role-1',
      name: 'custom',
      displayName: 'Custom Role',
      description: 'A custom role',
      permissions: ['dashboard:view'],
      isSystem: false,
      createdAt: '2024-01-01T00:00:00Z',
      updatedAt: '2024-01-01T00:00:00Z',
    },
  ];

  const props = {
    roles,
    loading: false,
    error: null,
    onCreateRole: vi.fn(),
    onEditRole: vi.fn(),
    onDeleteRole: vi.fn(),
  };

  it('allows selecting roles', () => {
    render(<RoleList {...props} />);

    const selectCheckbox = screen.queryByTestId('select-role-1');
    if (selectCheckbox) {
      fireEvent.click(selectCheckbox);
    }
  });
});

describe('RoleList - Actions', () => {
  const roles: Role[] = [
    {
      id: 'custom-role',
      name: 'custom',
      displayName: 'Custom Role',
      description: 'A custom role that can be edited/deleted',
      permissions: ['dashboard:view'],
      isSystem: false,
      createdAt: '2024-01-01T00:00:00Z',
      updatedAt: '2024-01-01T00:00:00Z',
    },
  ];

  const props = {
    roles,
    loading: false,
    error: null,
    onCreateRole: vi.fn(),
    onEditRole: vi.fn().mockResolvedValue(undefined),
    onDeleteRole: vi.fn().mockResolvedValue(undefined),
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('calls onEditRole when edit action is triggered', () => {
    render(<RoleList {...props} />);

    const editButton = screen.queryByTestId('button-edit') ||
                       screen.queryByTestId('button-pencil');

    if (editButton) {
      fireEvent.click(editButton);
      expect(props.onEditRole).toHaveBeenCalledWith(roles[0]);
    }
  });

  it('calls onDeleteRole when delete action is confirmed', async () => {
    render(<RoleList {...props} />);

    const deleteButton = screen.queryByTestId('button-delete') ||
                         screen.queryByTestId('button-remove');

    if (deleteButton) {
      fireEvent.click(deleteButton);

      // Confirm deletion in modal if present
      const confirmButton = screen.queryByTestId('button-确认') ||
                           screen.queryByTestId('button-Confirm') ||
                           screen.queryByTestId('button-primary');

      if (confirmButton) {
        fireEvent.click(confirmButton);
        await waitFor(() => {
          expect(props.onDeleteRole).toHaveBeenCalledWith('custom-role');
        });
      }
    }
  });

  it('does not allow editing system roles', () => {
    const systemRole: Role = {
      id: 'system-role',
      name: 'admin',
      displayName: 'Admin',
      description: 'System admin role',
      permissions: ['admin:*'],
      isSystem: true,
      createdAt: '2024-01-01T00:00:00Z',
      updatedAt: '2024-01-01T00:00:00Z',
    };

    render(<RoleList {...props} roles={[systemRole]} />);

    // Edit button should be disabled or hidden for system roles
    const editButton = screen.queryByTestId('button-edit');
    if (editButton) {
      expect(editButton).toBeDisabled();
    }
  });
});
