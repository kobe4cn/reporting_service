/**
 * SQLQueryPage 测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { BrowserRouter } from 'react-router-dom';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import React from 'react';
import { SQLQueryPage } from '../SQLQueryPage';
import * as queryService from '@/services/query.service';
import * as dataSourceService from '@/services/datasource.service';
import type { QueryResult } from '@/types';

// Mock services
vi.mock('@/services/query.service', () => ({
  executeQuery: vi.fn(),
  validateQuery: vi.fn(),
  getQueryHistory: vi.fn(),
  saveQuery: vi.fn(),
  formatSQL: vi.fn(),
}));

vi.mock('@/services/datasource.service', () => ({
  getDataSources: vi.fn(),
  getSchemas: vi.fn(),
  getTables: vi.fn(),
  getColumns: vi.fn(),
}));

// Mock stores
vi.mock('@/stores', () => ({
  useUIStore: vi.fn(() => ({
    resolvedTheme: 'light',
    setBreadcrumbs: vi.fn(),
  })),
}));

// Mock Monaco Editor
vi.mock('@monaco-editor/react', () => ({
  default: ({ value, onChange }: { value: string; onChange?: (v: string) => void }) => (
    <textarea
      data-testid="sql-editor"
      value={value}
      onChange={(e) => onChange?.(e.target.value)}
    />
  ),
}));

const createWrapper = () => {
  const queryClient = new QueryClient({
    defaultOptions: {
      queries: { retry: false },
    },
  });

  return ({ children }: { children: React.ReactNode }) =>
    React.createElement(
      QueryClientProvider,
      { client: queryClient },
      React.createElement(BrowserRouter, null, children)
    );
};

describe('SQLQueryPage', () => {
  const mockDataSources = {
    items: [
      {
        id: 'ds-1',
        name: '生产数据库',
        type: 'postgresql',
        status: 'active',
      },
      {
        id: 'ds-2',
        name: '数据仓库',
        type: 'snowflake',
        status: 'active',
      },
    ],
    total: 2,
  };

  const mockQueryResult: QueryResult = {
    columns: [
      { name: 'id', type: 'integer' },
      { name: 'name', type: 'varchar' },
      { name: 'total', type: 'decimal' },
    ],
    rows: [
      [1, '产品 A', 1250.0],
      [2, '产品 B', 890.5],
      [3, '产品 C', 2100.0],
    ],
    rowCount: 3,
    executionTime: 0.125,
    truncated: false,
  };

  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(dataSourceService.getDataSources).mockResolvedValue(mockDataSources);
    vi.mocked(queryService.executeQuery).mockResolvedValue(mockQueryResult);
    vi.mocked(queryService.getQueryHistory).mockResolvedValue({ items: [], total: 0 });
  });

  it('应该渲染页面标题', () => {
    render(<SQLQueryPage />, { wrapper: createWrapper() });

    expect(screen.getByText('SQL 查询工作台')).toBeInTheDocument();
  });

  it('应该显示数据源选择器', () => {
    render(<SQLQueryPage />, { wrapper: createWrapper() });

    expect(screen.getByText('数据源')).toBeInTheDocument();
  });

  it('应该显示 Schema 浏览器', () => {
    render(<SQLQueryPage />, { wrapper: createWrapper() });

    expect(screen.getByText('Schema 浏览器')).toBeInTheDocument();
  });

  it('应该显示 SQL 编辑器', () => {
    render(<SQLQueryPage />, { wrapper: createWrapper() });

    expect(screen.getByText('SQL 编辑器')).toBeInTheDocument();
  });

  it('执行按钮应该存在', () => {
    render(<SQLQueryPage />, { wrapper: createWrapper() });

    expect(screen.getByRole('button', { name: /执行|运行/i })).toBeInTheDocument();
  });

  it('点击执行应该调用查询服务', async () => {
    render(<SQLQueryPage />, { wrapper: createWrapper() });

    // 输入 SQL
    const editor = screen.getByTestId('sql-editor');
    fireEvent.change(editor, { target: { value: 'SELECT * FROM users' } });

    // 点击执行
    const executeButton = screen.getByRole('button', { name: /执行|运行/i });
    fireEvent.click(executeButton);

    await waitFor(() => {
      expect(queryService.executeQuery).toHaveBeenCalled();
    });
  });

  it('查询结果应该显示表格', async () => {
    render(<SQLQueryPage />, { wrapper: createWrapper() });

    // 输入并执行 SQL
    const editor = screen.getByTestId('sql-editor');
    fireEvent.change(editor, { target: { value: 'SELECT * FROM products' } });

    const executeButton = screen.getByRole('button', { name: /执行|运行/i });
    fireEvent.click(executeButton);

    await waitFor(() => {
      expect(screen.getByText('产品 A')).toBeInTheDocument();
      expect(screen.getByText('产品 B')).toBeInTheDocument();
    });
  });

  it('应该显示执行时间', async () => {
    render(<SQLQueryPage />, { wrapper: createWrapper() });

    const editor = screen.getByTestId('sql-editor');
    fireEvent.change(editor, { target: { value: 'SELECT 1' } });

    const executeButton = screen.getByRole('button', { name: /执行|运行/i });
    fireEvent.click(executeButton);

    await waitFor(() => {
      expect(screen.getByText(/0\.125|125.*ms/i)).toBeInTheDocument();
    });
  });

  it('应该显示行数统计', async () => {
    render(<SQLQueryPage />, { wrapper: createWrapper() });

    const editor = screen.getByTestId('sql-editor');
    fireEvent.change(editor, { target: { value: 'SELECT * FROM products' } });

    const executeButton = screen.getByRole('button', { name: /执行|运行/i });
    fireEvent.click(executeButton);

    await waitFor(() => {
      expect(screen.getByText(/3.*行|3 rows/i)).toBeInTheDocument();
    });
  });

  it('保存按钮应该存在', () => {
    render(<SQLQueryPage />, { wrapper: createWrapper() });

    expect(screen.getByRole('button', { name: /保存/i })).toBeInTheDocument();
  });

  it('查询错误应该显示错误信息', async () => {
    vi.mocked(queryService.executeQuery).mockRejectedValue(
      new Error('Syntax error near "SELCT"')
    );

    render(<SQLQueryPage />, { wrapper: createWrapper() });

    const editor = screen.getByTestId('sql-editor');
    fireEvent.change(editor, { target: { value: 'SELCT * FROM users' } });

    const executeButton = screen.getByRole('button', { name: /执行|运行/i });
    fireEvent.click(executeButton);

    await waitFor(() => {
      expect(screen.getByText(/错误|Syntax error/i)).toBeInTheDocument();
    });
  });

  it('格式化按钮应该调用格式化服务', async () => {
    vi.mocked(queryService.formatSQL).mockResolvedValue({
      formatted: 'SELECT\n  *\nFROM\n  users',
    });

    render(<SQLQueryPage />, { wrapper: createWrapper() });

    const formatButton = screen.getByRole('button', { name: /格式化/i });
    fireEvent.click(formatButton);

    await waitFor(() => {
      expect(queryService.formatSQL).toHaveBeenCalled();
    });
  });

  it('切换数据源应该刷新 Schema', async () => {
    render(<SQLQueryPage />, { wrapper: createWrapper() });

    // 找到数据源选择器并更改
    const dataSourceSelect = screen.getByText('选择数据源').closest('button') ||
      screen.getByRole('combobox');

    if (dataSourceSelect) {
      fireEvent.click(dataSourceSelect);

      await waitFor(() => {
        const option = screen.getByText('数据仓库');
        fireEvent.click(option);
      });

      // 应该刷新 Schema
      expect(dataSourceService.getSchemas).toHaveBeenCalled();
    }
  });
});
