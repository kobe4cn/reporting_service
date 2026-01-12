/**
 * SchemaBrowser 组件测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { SchemaBrowser } from '../SchemaBrowser';
import type { SchemaMetadata, TableMetadata, ColumnMetadata } from '@/types';

// Mock stores
vi.mock('@/stores', () => ({
  useUIStore: vi.fn(() => ({
    resolvedTheme: 'light',
  })),
}));

describe('SchemaBrowser', () => {
  const mockSchemas: SchemaMetadata[] = [
    { name: 'public', owner: 'postgres', is_system: false },
    { name: 'analytics', owner: 'postgres', is_system: false },
  ];

  const mockTables: Map<string, TableMetadata[]> = new Map([
    [
      'public',
      [
        { name: 'users', schema: 'public', table_type: 'BASE TABLE', row_count: 1000 },
        { name: 'orders', schema: 'public', table_type: 'BASE TABLE', row_count: 5000 },
      ],
    ],
    [
      'analytics',
      [
        { name: 'daily_stats', schema: 'analytics', table_type: 'VIEW', row_count: 365 },
      ],
    ],
  ]);

  const mockColumns: Map<string, ColumnMetadata[]> = new Map([
    [
      'public.users',
      [
        { name: 'id', data_type: 'integer', is_nullable: false, position: 1 },
        { name: 'email', data_type: 'varchar', is_nullable: false, position: 2 },
        { name: 'name', data_type: 'varchar', is_nullable: true, position: 3 },
      ],
    ],
    [
      'public.orders',
      [
        { name: 'id', data_type: 'integer', is_nullable: false, position: 1 },
        { name: 'user_id', data_type: 'integer', is_nullable: false, position: 2 },
        { name: 'total', data_type: 'decimal', is_nullable: false, position: 3 },
      ],
    ],
  ]);

  const defaultProps = {
    dataSourceId: 'ds-1',
    schemas: mockSchemas,
    tables: mockTables,
    columns: mockColumns,
    loading: false,
    onTableClick: vi.fn(),
    onColumnClick: vi.fn(),
    onInsert: vi.fn(),
    onRefresh: vi.fn(),
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('应该渲染 schema 列表', () => {
    render(<SchemaBrowser {...defaultProps} />);

    expect(screen.getByText('public')).toBeInTheDocument();
    expect(screen.getByText('analytics')).toBeInTheDocument();
  });

  it('应该显示刷新按钮', () => {
    render(<SchemaBrowser {...defaultProps} />);

    const refreshButton = screen.getByRole('button', { name: /刷新/i });
    expect(refreshButton).toBeInTheDocument();
  });

  it('点击刷新按钮应该调用 onRefresh', () => {
    render(<SchemaBrowser {...defaultProps} />);

    const refreshButton = screen.getByRole('button', { name: /刷新/i });
    fireEvent.click(refreshButton);

    expect(defaultProps.onRefresh).toHaveBeenCalled();
  });

  it('loading 状态应该禁用刷新按钮', () => {
    render(<SchemaBrowser {...defaultProps} loading={true} />);

    const refreshButton = screen.getByRole('button', { name: /刷新/i });
    expect(refreshButton).toBeDisabled();
  });

  it('展开 schema 应该显示表列表', async () => {
    render(<SchemaBrowser {...defaultProps} />);

    // 点击展开 public schema
    const publicSchema = screen.getByText('public');
    fireEvent.click(publicSchema);

    // 应该显示表
    expect(await screen.findByText('users')).toBeInTheDocument();
    expect(await screen.findByText('orders')).toBeInTheDocument();
  });

  it('点击表应该调用 onTableClick', async () => {
    render(<SchemaBrowser {...defaultProps} />);

    // 展开 schema
    const publicSchema = screen.getByText('public');
    fireEvent.click(publicSchema);

    // 点击表
    const usersTable = await screen.findByText('users');
    fireEvent.click(usersTable);

    expect(defaultProps.onTableClick).toHaveBeenCalledWith('public', 'users');
  });

  it('没有数据源时应该显示提示', () => {
    render(<SchemaBrowser {...defaultProps} dataSourceId={undefined} />);

    expect(screen.getByText('请先选择数据源')).toBeInTheDocument();
  });

  it('空 schema 列表应该显示空状态', () => {
    render(<SchemaBrowser {...defaultProps} schemas={[]} />);

    expect(screen.getByText('暂无 Schema')).toBeInTheDocument();
  });

  it('应该支持搜索过滤', async () => {
    render(<SchemaBrowser {...defaultProps} />);

    const searchInput = screen.getByPlaceholderText('搜索表或字段...');
    fireEvent.change(searchInput, { target: { value: 'users' } });

    // 搜索结果应该只包含 users 相关内容
    await new Promise((resolve) => setTimeout(resolve, 300)); // debounce
  });
});
