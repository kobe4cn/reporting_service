/**
 * ER 图编辑器组件
 *
 * 可视化数据建模工具，支持：
 * - 表的拖拽布局
 * - 关系的可视化创建和编辑
 * - 字段配置
 * - 自动布局算法
 * - 缩放和平移
 */

import React, { useState, useCallback, useMemo, useRef, useEffect } from 'react';
import ReactFlow, {
  Background,
  Controls,
  MiniMap,
  Panel,
  ReactFlowProvider,
  useNodesState,
  useEdgesState,
  addEdge,
  Connection,
  Edge,
  Node,
  NodeTypes,
  EdgeTypes,
  MarkerType,
  BackgroundVariant,
  useReactFlow,
} from 'reactflow';
import 'reactflow/dist/style.css';
import {
  Box,
  Button,
  SpaceBetween,
  Modal,
  FormField,
  Input,
  Select,
  Container,
  Header,
  Toggle,
  Alert,
} from '@cloudscape-design/components';
import { TableNode, TableNodeData } from './TableNode';
import { RelationshipEdge, RelationshipEdgeData } from './RelationshipEdge';
import type {
  DatasetSchemaConfig,
  DatasetTableConfig as TableConfig,
  RelationshipConfig,
  RelationshipType,
} from '../../types';

// ============================================================================
// 类型定义
// ============================================================================

interface ERDiagramEditorProps {
  /** 数据集 Schema 配置 */
  schemaConfig: DatasetSchemaConfig;
  /** 是否只读 */
  readonly?: boolean;
  /** 配置变更回调 */
  onChange?: (config: DatasetSchemaConfig) => void;
  /** 表选中回调 */
  onTableSelect?: (tableId: string | null) => void;
  /** 字段选中回调 */
  onFieldSelect?: (tableId: string, fieldId: string) => void;
}

interface LayoutPosition {
  x: number;
  y: number;
}

// ============================================================================
// 节点和边类型注册
// ============================================================================

const nodeTypes: NodeTypes = {
  tableNode: TableNode,
};

const edgeTypes: EdgeTypes = {
  relationshipEdge: RelationshipEdge,
};

// ============================================================================
// 自动布局算法
// ============================================================================

const calculateAutoLayout = (
  tables: TableConfig[],
  relationships: RelationshipConfig[]
): Map<string, LayoutPosition> => {
  const positions = new Map<string, LayoutPosition>();
  const visited = new Set<string>();
  const tableWidth = 250;
  const tableHeight = 200;
  const horizontalGap = 100;
  const verticalGap = 80;

  // 构建邻接表
  const adjacency = new Map<string, Set<string>>();
  tables.forEach((t) => adjacency.set(t.id, new Set()));

  relationships.forEach((rel) => {
    const fromTable = tables.find((t) => t.fields.some((f) => f.id === rel.fromField))?.id;
    const toTable = tables.find((t) => t.fields.some((f) => f.id === rel.toField))?.id;
    if (fromTable && toTable) {
      adjacency.get(fromTable)?.add(toTable);
      adjacency.get(toTable)?.add(fromTable);
    }
  });

  // BFS 布局
  const queue: Array<{ id: string; level: number; index: number }> = [];
  let currentLevel = 0;
  let currentIndex = 0;

  // 从连接最多的表开始
  const sortedTables = [...tables].sort((a, b) => {
    const aConnections = adjacency.get(a.id)?.size || 0;
    const bConnections = adjacency.get(b.id)?.size || 0;
    return bConnections - aConnections;
  });

  if (sortedTables.length > 0) {
    queue.push({ id: sortedTables[0].id, level: 0, index: 0 });
    visited.add(sortedTables[0].id);
  }

  // 添加未连接的表
  sortedTables.forEach((t) => {
    if (!visited.has(t.id)) {
      queue.push({ id: t.id, level: currentLevel, index: currentIndex++ });
      visited.add(t.id);
    }
  });

  const levelCounts = new Map<number, number>();

  while (queue.length > 0) {
    const { id, level, index } = queue.shift()!;
    const levelCount = levelCounts.get(level) || 0;
    levelCounts.set(level, levelCount + 1);

    positions.set(id, {
      x: level * (tableWidth + horizontalGap),
      y: levelCount * (tableHeight + verticalGap),
    });

    const neighbors = adjacency.get(id) || new Set();
    neighbors.forEach((neighborId) => {
      if (!visited.has(neighborId)) {
        visited.add(neighborId);
        queue.push({ id: neighborId, level: level + 1, index: 0 });
      }
    });
  }

  return positions;
};

// ============================================================================
// 转换函数
// ============================================================================

const schemaToNodes = (
  schema: DatasetSchemaConfig,
  positions: Map<string, LayoutPosition>,
  selectedTableId: string | null,
  onFieldClick: (fieldId: string) => void,
  onTableDoubleClick: (tableId: string) => void
): Node<TableNodeData>[] => {
  return schema.tables.map((table) => {
    const pos = positions.get(table.id) || { x: 0, y: 0 };

    // 找出主键和外键
    const primaryKeys: string[] = [];
    const foreignKeys = new Map<string, { targetTable: string; targetField: string }>();

    schema.relationships.forEach((rel) => {
      if (rel.fromTable === table.id || table.fields.some((f) => f.id === rel.fromField)) {
        const targetTable = schema.tables.find(
          (t) => t.id === rel.toTable || t.fields.some((f) => f.id === rel.toField)
        );
        if (targetTable) {
          foreignKeys.set(rel.fromField, {
            targetTable: targetTable.name,
            targetField: rel.toField,
          });
        }
      }
    });

    return {
      id: table.id,
      type: 'tableNode',
      position: pos,
      data: {
        table,
        primaryKeys,
        foreignKeys,
        isSelected: table.id === selectedTableId,
        onFieldClick,
        onTableDoubleClick,
      },
    };
  });
};

const schemaToEdges = (
  schema: DatasetSchemaConfig,
  onEdit: (relationshipId: string) => void,
  onDelete: (relationshipId: string) => void
): Edge<RelationshipEdgeData>[] => {
  return schema.relationships.map((rel) => ({
    id: rel.id,
    source: rel.fromTable || schema.tables.find((t) => t.fields.some((f) => f.id === rel.fromField))?.id || '',
    target: rel.toTable || schema.tables.find((t) => t.fields.some((f) => f.id === rel.toField))?.id || '',
    sourceHandle: `${rel.fromField}-right`,
    targetHandle: `${rel.toField}-left`,
    type: 'relationshipEdge',
    data: {
      relationshipId: rel.id,
      name: rel.name,
      relationshipType: rel.relationshipType,
      fromField: rel.fromField,
      toField: rel.toField,
      active: rel.active,
      onEdit,
      onDelete,
    },
  }));
};

// ============================================================================
// 内部编辑器组件
// ============================================================================

const ERDiagramEditorInner: React.FC<ERDiagramEditorProps> = ({
  schemaConfig,
  readonly = false,
  onChange,
  onTableSelect,
  onFieldSelect,
}) => {
  const reactFlowWrapper = useRef<HTMLDivElement>(null);
  const { fitView } = useReactFlow();

  // 状态
  const [selectedTableId, setSelectedTableId] = useState<string | null>(null);
  const [positions, setPositions] = useState<Map<string, LayoutPosition>>(() =>
    calculateAutoLayout(schemaConfig.tables, schemaConfig.relationships)
  );

  // 关系编辑模态框
  const [showRelationshipModal, setShowRelationshipModal] = useState(false);
  const [editingRelationship, setEditingRelationship] = useState<RelationshipConfig | null>(null);
  const [relationshipForm, setRelationshipForm] = useState({
    name: '',
    relationshipType: 'one_to_many' as RelationshipType,
    active: true,
  });

  // 节点和边
  const [nodes, setNodes, onNodesChange] = useNodesState([]);
  const [edges, setEdges, onEdgesChange] = useEdgesState([]);

  // 回调函数
  const handleFieldClick = useCallback(
    (fieldId: string) => {
      const table = schemaConfig.tables.find((t) => t.fields.some((f) => f.id === fieldId));
      if (table) {
        onFieldSelect?.(table.id, fieldId);
      }
    },
    [schemaConfig.tables, onFieldSelect]
  );

  const handleTableDoubleClick = useCallback(
    (tableId: string) => {
      setSelectedTableId(tableId);
      onTableSelect?.(tableId);
    },
    [onTableSelect]
  );

  const handleEditRelationship = useCallback((relationshipId: string) => {
    const rel = schemaConfig.relationships.find((r) => r.id === relationshipId);
    if (rel) {
      setEditingRelationship(rel);
      setRelationshipForm({
        name: rel.name,
        relationshipType: rel.relationshipType,
        active: rel.active,
      });
      setShowRelationshipModal(true);
    }
  }, [schemaConfig.relationships]);

  const handleDeleteRelationship = useCallback(
    (relationshipId: string) => {
      if (readonly) return;

      const newRelationships = schemaConfig.relationships.filter((r) => r.id !== relationshipId);
      onChange?.({
        ...schemaConfig,
        relationships: newRelationships,
      });
    },
    [schemaConfig, readonly, onChange]
  );

  // 更新节点和边
  useEffect(() => {
    const newNodes = schemaToNodes(
      schemaConfig,
      positions,
      selectedTableId,
      handleFieldClick,
      handleTableDoubleClick
    );
    const newEdges = schemaToEdges(
      schemaConfig,
      handleEditRelationship,
      handleDeleteRelationship
    );
    setNodes(newNodes);
    setEdges(newEdges);
  }, [
    schemaConfig,
    positions,
    selectedTableId,
    handleFieldClick,
    handleTableDoubleClick,
    handleEditRelationship,
    handleDeleteRelationship,
    setNodes,
    setEdges,
  ]);

  // 节点拖拽结束时保存位置
  const onNodeDragStop = useCallback(
    (_: React.MouseEvent, node: Node) => {
      setPositions((prev) => {
        const next = new Map(prev);
        next.set(node.id, node.position);
        return next;
      });
    },
    []
  );

  // 创建新连接（关系）
  const onConnect = useCallback(
    (connection: Connection) => {
      if (readonly) return;

      // 提取字段 ID
      const sourceFieldId = connection.sourceHandle?.replace('-right', '') || '';
      const targetFieldId = connection.targetHandle?.replace('-left', '') || '';

      // 创建新关系
      const newRelationship: RelationshipConfig = {
        id: `rel-${Date.now()}`,
        name: `${sourceFieldId}_${targetFieldId}`,
        fromTable: connection.source || '',
        fromField: sourceFieldId,
        toTable: connection.target || '',
        toField: targetFieldId,
        relationshipType: 'one_to_many',
        active: true,
      };

      onChange?.({
        ...schemaConfig,
        relationships: [...schemaConfig.relationships, newRelationship],
      });
    },
    [schemaConfig, readonly, onChange]
  );

  // 自动布局
  const handleAutoLayout = useCallback(() => {
    const newPositions = calculateAutoLayout(
      schemaConfig.tables,
      schemaConfig.relationships
    );
    setPositions(newPositions);
    setTimeout(() => fitView({ padding: 0.1 }), 100);
  }, [schemaConfig, fitView]);

  // 保存关系编辑
  const handleSaveRelationship = useCallback(() => {
    if (!editingRelationship) return;

    const updatedRelationships = schemaConfig.relationships.map((r) =>
      r.id === editingRelationship.id
        ? {
            ...r,
            name: relationshipForm.name,
            relationshipType: relationshipForm.relationshipType,
            active: relationshipForm.active,
          }
        : r
    );

    onChange?.({
      ...schemaConfig,
      relationships: updatedRelationships,
    });

    setShowRelationshipModal(false);
    setEditingRelationship(null);
  }, [editingRelationship, relationshipForm, schemaConfig, onChange]);

  return (
    <div ref={reactFlowWrapper} style={{ width: '100%', height: '100%' }}>
      <ReactFlow
        nodes={nodes}
        edges={edges}
        onNodesChange={onNodesChange}
        onEdgesChange={onEdgesChange}
        onNodeDragStop={onNodeDragStop}
        onConnect={onConnect}
        nodeTypes={nodeTypes}
        edgeTypes={edgeTypes}
        fitView
        snapToGrid
        snapGrid={[15, 15]}
        defaultEdgeOptions={{
          type: 'relationshipEdge',
          markerEnd: { type: MarkerType.ArrowClosed },
        }}
        connectionLineStyle={{ stroke: '#0972d3', strokeWidth: 2 }}
        nodesDraggable={!readonly}
        nodesConnectable={!readonly}
        elementsSelectable={true}
      >
        <Background variant={BackgroundVariant.Dots} gap={20} size={1} />
        <Controls />
        <MiniMap
          nodeColor={(node) => (node.selected ? '#0972d3' : '#e0e0e0')}
          maskColor="rgba(255, 255, 255, 0.8)"
        />

        {/* 工具栏 */}
        <Panel position="top-left">
          <Box padding="xs">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={handleAutoLayout} iconName="refresh">
                自动布局
              </Button>
              <Button onClick={() => fitView({ padding: 0.1 })} iconName="zoom-to-fit">
                适应视图
              </Button>
            </SpaceBetween>
          </Box>
        </Panel>

        {/* 图例 */}
        <Panel position="bottom-left">
          <Box padding="xs">
            <Container>
              <SpaceBetween size="xxs">
                <div style={{ fontSize: 12, fontWeight: 600 }}>图例</div>
                <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 11 }}>
                  <span style={{ color: '#4CAF50' }}>●</span> 1:1 一对一
                </div>
                <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 11 }}>
                  <span style={{ color: '#2196F3' }}>●</span> 1:N / N:1 一对多
                </div>
                <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 11 }}>
                  <span style={{ color: '#FF9800' }}>●</span> N:M 多对多
                </div>
              </SpaceBetween>
            </Container>
          </Box>
        </Panel>

        {/* 提示信息 */}
        {schemaConfig.tables.length === 0 && (
          <Panel position="top-center">
            <Alert type="info">
              暂无表。请先添加数据表，然后通过拖拽字段连接点创建关系。
            </Alert>
          </Panel>
        )}
      </ReactFlow>

      {/* 关系编辑模态框 */}
      <Modal
        visible={showRelationshipModal}
        onDismiss={() => setShowRelationshipModal(false)}
        header="编辑关系"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setShowRelationshipModal(false)}>取消</Button>
              <Button variant="primary" onClick={handleSaveRelationship}>
                保存
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="m">
          <FormField label="关系名称">
            <Input
              value={relationshipForm.name}
              onChange={({ detail }) =>
                setRelationshipForm((prev) => ({ ...prev, name: detail.value }))
              }
            />
          </FormField>

          <FormField label="关系类型">
            <Select
              selectedOption={{
                value: relationshipForm.relationshipType,
                label: {
                  one_to_one: '一对一 (1:1)',
                  one_to_many: '一对多 (1:N)',
                  many_to_one: '多对一 (N:1)',
                  many_to_many: '多对多 (N:M)',
                }[relationshipForm.relationshipType],
              }}
              onChange={({ detail }) =>
                setRelationshipForm((prev) => ({
                  ...prev,
                  relationshipType: detail.selectedOption.value as RelationshipType,
                }))
              }
              options={[
                { value: 'one_to_one', label: '一对一 (1:1)' },
                { value: 'one_to_many', label: '一对多 (1:N)' },
                { value: 'many_to_one', label: '多对一 (N:1)' },
                { value: 'many_to_many', label: '多对多 (N:M)' },
              ]}
            />
          </FormField>

          <FormField label="启用状态">
            <Toggle
              checked={relationshipForm.active}
              onChange={({ detail }) =>
                setRelationshipForm((prev) => ({ ...prev, active: detail.checked }))
              }
            >
              {relationshipForm.active ? '已启用' : '已禁用'}
            </Toggle>
          </FormField>
        </SpaceBetween>
      </Modal>
    </div>
  );
};

// ============================================================================
// 导出组件（包装 ReactFlowProvider）
// ============================================================================

export const ERDiagramEditor: React.FC<ERDiagramEditorProps> = (props) => {
  return (
    <ReactFlowProvider>
      <ERDiagramEditorInner {...props} />
    </ReactFlowProvider>
  );
};

export default ERDiagramEditor;
