/**
 * ERDiagramEditor 组件测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import { ERDiagramEditor } from '../ERDiagramEditor';
import type { Dataset } from '@/types';

// Mock React Flow
vi.mock('reactflow', () => ({
  default: ({ children, nodes, edges }: any) => (
    <div data-testid="react-flow">
      <div data-testid="nodes-count">{nodes?.length || 0}</div>
      <div data-testid="edges-count">{edges?.length || 0}</div>
      {children}
    </div>
  ),
  Background: () => <div data-testid="background" />,
  Controls: () => <div data-testid="controls" />,
  MiniMap: () => <div data-testid="minimap" />,
  Panel: ({ children, position }: any) => (
    <div data-testid={`panel-${position}`}>{children}</div>
  ),
  useNodesState: (initial: any[]) => [initial || [], vi.fn(), vi.fn()],
  useEdgesState: (initial: any[]) => [initial || [], vi.fn(), vi.fn()],
  useReactFlow: () => ({
    fitView: vi.fn(),
    getNodes: vi.fn(() => []),
    getEdges: vi.fn(() => []),
  }),
  ReactFlowProvider: ({ children }: any) => children,
  MarkerType: { ArrowClosed: 'arrowclosed' },
  Position: { Top: 'top', Bottom: 'bottom', Left: 'left', Right: 'right' },
}));

// Mock stores
vi.mock('@/stores', () => ({
  useUIStore: vi.fn(() => ({
    resolvedTheme: 'light',
  })),
}));

describe('ERDiagramEditor', () => {
  const mockDataset: Dataset = {
    id: 'ds-1',
    tenantId: 'tenant-1',
    workspaceId: 'ws-1',
    name: 'Test Dataset',
    description: 'Test description',
    dataSourceId: 'source-1',
    tables: [
      {
        id: 'table-1',
        name: 'users',
        alias: 'Users',
        schema: 'public',
        fields: [
          { id: 'f1', name: 'id', alias: 'ID', dataType: 'integer', isPrimaryKey: true },
          { id: 'f2', name: 'name', alias: 'Name', dataType: 'varchar' },
        ],
      },
      {
        id: 'table-2',
        name: 'orders',
        alias: 'Orders',
        schema: 'public',
        fields: [
          { id: 'f3', name: 'id', alias: 'ID', dataType: 'integer', isPrimaryKey: true },
          { id: 'f4', name: 'user_id', alias: 'User ID', dataType: 'integer' },
        ],
      },
    ],
    relationships: [
      {
        id: 'rel-1',
        sourceTableId: 'table-1',
        sourceFieldId: 'f1',
        targetTableId: 'table-2',
        targetFieldId: 'f4',
        type: 'one-to-many',
      },
    ],
    calculatedFields: [],
    status: 'active',
    createdBy: 'user-1',
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
  };

  const defaultProps = {
    dataset: mockDataset,
    readOnly: false,
    onAddTable: vi.fn(),
    onRemoveTable: vi.fn(),
    onUpdateTable: vi.fn(),
    onAddRelationship: vi.fn(),
    onRemoveRelationship: vi.fn(),
    onUpdateRelationship: vi.fn(),
    onFieldSelect: vi.fn(),
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('应该渲染 React Flow 画布', () => {
    render(<ERDiagramEditor {...defaultProps} />);

    expect(screen.getByTestId('react-flow')).toBeInTheDocument();
  });

  it('应该渲染正确数量的节点', () => {
    render(<ERDiagramEditor {...defaultProps} />);

    const nodesCount = screen.getByTestId('nodes-count');
    expect(nodesCount.textContent).toBe('2'); // 2 tables
  });

  it('应该渲染正确数量的边', () => {
    render(<ERDiagramEditor {...defaultProps} />);

    const edgesCount = screen.getByTestId('edges-count');
    expect(edgesCount.textContent).toBe('1'); // 1 relationship
  });

  it('应该渲染控制面板', () => {
    render(<ERDiagramEditor {...defaultProps} />);

    expect(screen.getByTestId('controls')).toBeInTheDocument();
    expect(screen.getByTestId('minimap')).toBeInTheDocument();
  });

  it('只读模式下不应该显示编辑按钮', () => {
    render(<ERDiagramEditor {...defaultProps} readOnly={true} />);

    expect(screen.queryByText('添加表')).not.toBeInTheDocument();
  });

  it('编辑模式下应该显示工具栏', () => {
    render(<ERDiagramEditor {...defaultProps} readOnly={false} />);

    expect(screen.getByText('添加表')).toBeInTheDocument();
  });

  it('没有 dataset 时应该显示空状态', () => {
    render(<ERDiagramEditor {...defaultProps} dataset={undefined as any} />);

    expect(screen.getByText('请先选择数据集')).toBeInTheDocument();
  });

  it('空表列表应该显示提示', () => {
    const emptyDataset = { ...mockDataset, tables: [] };
    render(<ERDiagramEditor {...defaultProps} dataset={emptyDataset} />);

    expect(screen.getByText('点击"添加表"开始建模')).toBeInTheDocument();
  });
});
