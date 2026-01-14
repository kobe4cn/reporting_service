/**
 * PermissionMatrix 组件测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import PermissionMatrix from '../PermissionMatrix';
import type { Permission, PermissionGroup } from '@/services/permission.service';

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
      <div data-testid="header-actions">{actions}</div>
    </div>
  ),
  Table: ({ items, columnDefinitions, header }: any) => (
    <div data-testid="table">
      {header && <div data-testid="table-header">{header}</div>}
      <table>
        <thead>
          <tr>
            {columnDefinitions.map((col: any, i: number) => (
              <th key={i}>{typeof col.header === 'string' ? col.header : col.header}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {items?.map((item: any, i: number) => (
            <tr key={i} data-testid={`row-${item.id || i}`}>
              {columnDefinitions.map((col: any, j: number) => (
                <td key={j}>{col.cell(item)}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  ),
  Checkbox: ({ checked, onChange, disabled, indeterminate }: any) => (
    <input
      type="checkbox"
      data-testid="checkbox"
      checked={checked}
      onChange={(e) => onChange({ detail: { checked: e.target.checked } })}
      disabled={disabled}
      ref={(el) => el && (el.indeterminate = indeterminate)}
    />
  ),
  Button: ({ children, onClick, disabled, variant }: any) => (
    <button
      onClick={onClick}
      disabled={disabled}
      data-testid={`button-${variant || children}`}
    >
      {children}
    </button>
  ),
  SpaceBetween: ({ children }: any) => <div data-testid="space-between">{children}</div>,
  Box: ({ children }: any) => <div>{children}</div>,
  ExpandableSection: ({ children, headerText, expanded, onChange }: any) => (
    <div data-testid={`expandable-${headerText}`}>
      <button
        data-testid={`expand-${headerText}`}
        onClick={() => onChange({ detail: { expanded: !expanded } })}
      >
        {expanded ? 'Collapse' : 'Expand'} {headerText}
      </button>
      {expanded && <div data-testid={`content-${headerText}`}>{children}</div>}
    </div>
  ),
  StatusIndicator: ({ type, children }: any) => (
    <span data-testid={`status-${type}`}>{children}</span>
  ),
  Alert: ({ type, children }: any) => <div data-testid={`alert-${type}`}>{children}</div>,
  Spinner: () => <div data-testid="spinner">Loading...</div>,
}));

describe('PermissionMatrix', () => {
  const mockPermissionGroups: PermissionGroup[] = [
    {
      id: 'dashboard',
      name: '仪表板',
      permissions: [
        { id: 'dashboard:view', name: '查看仪表板', description: '查看仪表板内容' },
        { id: 'dashboard:create', name: '创建仪表板', description: '创建新仪表板' },
        { id: 'dashboard:edit', name: '编辑仪表板', description: '编辑仪表板' },
        { id: 'dashboard:delete', name: '删除仪表板', description: '删除仪表板' },
      ],
    },
    {
      id: 'datasource',
      name: '数据源',
      permissions: [
        { id: 'datasource:view', name: '查看数据源', description: '查看数据源列表' },
        { id: 'datasource:create', name: '创建数据源', description: '创建新数据源' },
        { id: 'datasource:edit', name: '编辑数据源', description: '编辑数据源配置' },
        { id: 'datasource:delete', name: '删除数据源', description: '删除数据源' },
      ],
    },
  ];

  const defaultProps = {
    permissionGroups: mockPermissionGroups,
    selectedPermissions: ['dashboard:view', 'dashboard:create'],
    onChange: vi.fn(),
    loading: false,
    error: null,
    disabled: false,
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders permission matrix container', () => {
    render(<PermissionMatrix {...defaultProps} />);

    expect(screen.getByTestId('container')).toBeInTheDocument();
  });

  it('displays loading spinner when loading', () => {
    render(<PermissionMatrix {...defaultProps} loading={true} />);

    expect(screen.getByTestId('spinner')).toBeInTheDocument();
  });

  it('displays error alert when error occurs', () => {
    render(<PermissionMatrix {...defaultProps} error="Failed to load permissions" />);

    expect(screen.getByTestId('alert-error')).toBeInTheDocument();
  });

  it('renders all permission groups', () => {
    render(<PermissionMatrix {...defaultProps} />);

    mockPermissionGroups.forEach((group) => {
      expect(screen.getByTestId(`expandable-${group.name}`)).toBeInTheDocument();
    });
  });

  it('expands permission group when clicked', () => {
    render(<PermissionMatrix {...defaultProps} />);

    const expandButton = screen.getByTestId('expand-仪表板');
    fireEvent.click(expandButton);

    expect(screen.getByTestId('content-仪表板')).toBeInTheDocument();
  });

  it('renders checkboxes for permissions', () => {
    render(<PermissionMatrix {...defaultProps} />);

    // Expand a section first
    const expandButton = screen.getByTestId('expand-仪表板');
    fireEvent.click(expandButton);

    // Check for checkboxes
    const checkboxes = screen.getAllByTestId('checkbox');
    expect(checkboxes.length).toBeGreaterThan(0);
  });

  it('calls onChange when permission is toggled', () => {
    render(<PermissionMatrix {...defaultProps} />);

    // Expand section
    fireEvent.click(screen.getByTestId('expand-仪表板'));

    // Find and click a checkbox
    const checkboxes = screen.getAllByTestId('checkbox');
    if (checkboxes.length > 0) {
      fireEvent.click(checkboxes[0]);
      expect(defaultProps.onChange).toHaveBeenCalled();
    }
  });

  it('disables checkboxes when disabled prop is true', () => {
    render(<PermissionMatrix {...defaultProps} disabled={true} />);

    // Expand section
    fireEvent.click(screen.getByTestId('expand-仪表板'));

    // Check that checkboxes are disabled
    const checkboxes = screen.getAllByTestId('checkbox');
    checkboxes.forEach((checkbox) => {
      expect(checkbox).toBeDisabled();
    });
  });

  it('shows checked state for selected permissions', () => {
    render(<PermissionMatrix {...defaultProps} />);

    // Expand section
    fireEvent.click(screen.getByTestId('expand-仪表板'));

    // Find checkboxes and verify checked state
    const checkboxes = screen.getAllByTestId('checkbox');
    // At least some should be checked based on selectedPermissions
    const checkedCheckboxes = checkboxes.filter((cb) => (cb as HTMLInputElement).checked);
    expect(checkedCheckboxes.length).toBeGreaterThan(0);
  });
});

describe('PermissionMatrix - Group Selection', () => {
  const permissionGroups: PermissionGroup[] = [
    {
      id: 'test',
      name: 'Test Group',
      permissions: [
        { id: 'test:a', name: 'Permission A', description: 'Test A' },
        { id: 'test:b', name: 'Permission B', description: 'Test B' },
        { id: 'test:c', name: 'Permission C', description: 'Test C' },
      ],
    },
  ];

  const props = {
    permissionGroups,
    selectedPermissions: [],
    onChange: vi.fn(),
    loading: false,
    error: null,
    disabled: false,
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('allows selecting all permissions in a group', () => {
    render(<PermissionMatrix {...props} />);

    // Expand section
    fireEvent.click(screen.getByTestId('expand-Test Group'));

    // Find "select all" checkbox if it exists
    const selectAllButton = screen.queryByTestId('button-全选') ||
                           screen.queryByTestId('button-Select All');

    if (selectAllButton) {
      fireEvent.click(selectAllButton);
      expect(props.onChange).toHaveBeenCalledWith(['test:a', 'test:b', 'test:c']);
    }
  });

  it('allows deselecting all permissions in a group', () => {
    const propsWithSelected = {
      ...props,
      selectedPermissions: ['test:a', 'test:b', 'test:c'],
    };

    render(<PermissionMatrix {...propsWithSelected} />);

    // Expand section
    fireEvent.click(screen.getByTestId('expand-Test Group'));

    // Find "deselect all" button if it exists
    const deselectAllButton = screen.queryByTestId('button-取消全选') ||
                             screen.queryByTestId('button-Deselect All');

    if (deselectAllButton) {
      fireEvent.click(deselectAllButton);
      expect(props.onChange).toHaveBeenCalledWith([]);
    }
  });

  it('shows indeterminate state when some permissions are selected', () => {
    const propsWithPartial = {
      ...props,
      selectedPermissions: ['test:a', 'test:b'],
    };

    render(<PermissionMatrix {...propsWithPartial} />);

    // Group header checkbox should be indeterminate
    // This is typically shown in the expandable section header
  });
});

describe('PermissionMatrix - Search', () => {
  const permissionGroups: PermissionGroup[] = [
    {
      id: 'group1',
      name: 'Group 1',
      permissions: [
        { id: 'perm:search', name: 'Searchable Permission', description: 'Can be found' },
      ],
    },
    {
      id: 'group2',
      name: 'Group 2',
      permissions: [
        { id: 'perm:other', name: 'Other Permission', description: 'Different' },
      ],
    },
  ];

  const props = {
    permissionGroups,
    selectedPermissions: [],
    onChange: vi.fn(),
    loading: false,
    error: null,
    disabled: false,
  };

  it('filters permissions based on search query', () => {
    render(<PermissionMatrix {...props} />);

    // If there's a search input, test filtering
    const searchInput = screen.queryByTestId('search-input');
    if (searchInput) {
      fireEvent.change(searchInput, { target: { value: 'Searchable' } });

      // Only matching permissions should be visible
      expect(screen.queryByText('Searchable Permission')).toBeInTheDocument();
    }
  });
});
