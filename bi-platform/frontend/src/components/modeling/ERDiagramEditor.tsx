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
  /** 表位置（从父组件传入，实现 tab 切换后位置保持） */
  tablePositions?: Map<string, LayoutPosition>;
  /** 表位置变更回调 */
  onPositionsChange?: (positions: Map<string, LayoutPosition>) => void;
}

export interface LayoutPosition {
  x: number;
  y: number;
}

// ============================================================================
// 节点和边类型注册（在模块级别定义，确保引用稳定）
// ============================================================================

const NODE_TYPES: NodeTypes = {
  tableNode: TableNode,
};

const EDGE_TYPES: EdgeTypes = {
  relationshipEdge: RelationshipEdge,
};

// ============================================================================
// 自动布局算法
// ============================================================================

const calculateAutoLayout = (
  tables: TableConfig[],
  relationships: RelationshipConfig[],
  existingPositions?: Map<string, LayoutPosition>
): Map<string, LayoutPosition> => {
  const positions = new Map<string, LayoutPosition>();
  const tableWidth = 280;
  const tableHeight = 220;
  const horizontalGap = 120;
  const verticalGap = 100;

  // 如果没有表，直接返回空
  if (tables.length === 0) {
    return positions;
  }

  // 如果有关系，使用基于关系的智能布局
  if (relationships.length > 0) {
    const visited = new Set<string>();
    const adjacency = new Map<string, Set<string>>();
    tables.forEach((t) => adjacency.set(t.id, new Set()));

    relationships.forEach((rel) => {
      const fromTable = tables.find((t) => t.id === rel.fromTable || t.fields.some((f) => f.id === rel.fromField))?.id;
      const toTable = tables.find((t) => t.id === rel.toTable || t.fields.some((f) => f.id === rel.toField))?.id;
      if (fromTable && toTable && fromTable !== toTable) {
        adjacency.get(fromTable)?.add(toTable);
        adjacency.get(toTable)?.add(fromTable);
      }
    });

    // BFS 布局
    const queue: Array<{ id: string; level: number }> = [];
    const levelCounts = new Map<number, number>();

    // 从连接最多的表开始
    const sortedTables = [...tables].sort((a, b) => {
      const aConnections = adjacency.get(a.id)?.size || 0;
      const bConnections = adjacency.get(b.id)?.size || 0;
      return bConnections - aConnections;
    });

    if (sortedTables.length > 0) {
      queue.push({ id: sortedTables[0].id, level: 0 });
      visited.add(sortedTables[0].id);
    }

    while (queue.length > 0) {
      const { id, level } = queue.shift()!;
      const levelCount = levelCounts.get(level) || 0;
      levelCounts.set(level, levelCount + 1);

      positions.set(id, {
        x: level * (tableWidth + horizontalGap) + 50,
        y: levelCount * (tableHeight + verticalGap) + 50,
      });

      const neighbors = adjacency.get(id) || new Set();
      neighbors.forEach((neighborId) => {
        if (!visited.has(neighborId)) {
          visited.add(neighborId);
          queue.push({ id: neighborId, level: level + 1 });
        }
      });
    }

    // 处理未连接的表（放在最后一列的下方，使用网格布局）
    let orphanIndex = 0;
    const maxLevel = Math.max(...Array.from(levelCounts.keys()), 0);
    tables.forEach((t) => {
      if (!visited.has(t.id)) {
        const col = orphanIndex % 3;
        const row = Math.floor(orphanIndex / 3);
        positions.set(t.id, {
          x: (maxLevel + 1 + col) * (tableWidth + horizontalGap) + 50,
          y: row * (tableHeight + verticalGap) + 50,
        });
        orphanIndex++;
      }
    });
  } else {
    // 没有关系时，使用网格布局（每行最多 3 个表）
    const columnsPerRow = Math.min(3, Math.ceil(Math.sqrt(tables.length)));
    tables.forEach((table, index) => {
      const col = index % columnsPerRow;
      const row = Math.floor(index / columnsPerRow);
      positions.set(table.id, {
        x: col * (tableWidth + horizontalGap) + 50,
        y: row * (tableHeight + verticalGap) + 50,
      });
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
  tablePositions,
  onPositionsChange,
}) => {
  const reactFlowWrapper = useRef<HTMLDivElement>(null);
  const { fitView } = useReactFlow();

  // 状态
  const [selectedTableId, setSelectedTableId] = useState<string | null>(null);

  // 使用 ref 保存回调的最新引用，避免 useEffect 依赖问题
  const onPositionsChangeRef = useRef(onPositionsChange);
  // 使用 useEffect 更新 ref，避免在渲染期间产生副作用
  useEffect(() => {
    onPositionsChangeRef.current = onPositionsChange;
  }, [onPositionsChange]);

  // 计算当前表的 ID 列表（用于检测表是否真正变化）
  const currentTableIds = useMemo(() =>
    schemaConfig.tables.map(t => t.id).sort().join(','),
    [schemaConfig.tables]
  );

  // 初始化位置：优先使用父组件传入的位置，否则计算新布局
  const [positions, setPositions] = useState<Map<string, LayoutPosition>>(() => {
    if (tablePositions && tablePositions.size > 0) {
      return new Map(tablePositions);
    }
    return calculateAutoLayout(schemaConfig.tables, schemaConfig.relationships);
  });

  // 使用 ref 保存最新的 positions，供 effect 使用
  const positionsRef = useRef(positions);
  useEffect(() => {
    positionsRef.current = positions;
  }, [positions]);

  // 跟踪上一次的表 ID 列表
  const prevTableIdsRef = useRef<string>(currentTableIds);

  // 当表列表变化时，智能更新位置（保留已有位置，只为新表计算位置）
  useEffect(() => {
    if (currentTableIds !== prevTableIdsRef.current) {
      const currentPositions = positionsRef.current;
      const newPositions = new Map(currentPositions);
      const existingIds = new Set(newPositions.keys());
      const currentIds = new Set(schemaConfig.tables.map(t => t.id));

      // 移除已删除的表的位置
      existingIds.forEach(id => {
        if (!currentIds.has(id)) {
          newPositions.delete(id);
        }
      });

      // 为新增的表计算位置
      const newTables = schemaConfig.tables.filter(t => !existingIds.has(t.id));
      if (newTables.length > 0) {
        // 计算新表的布局（从现有位置的右下方开始）
        let maxX = 50, maxY = 50;
        newPositions.forEach(pos => {
          maxX = Math.max(maxX, pos.x);
          maxY = Math.max(maxY, pos.y);
        });

        newTables.forEach((table, index) => {
          const col = index % 3;
          const row = Math.floor(index / 3);
          newPositions.set(table.id, {
            x: maxX + 400 + col * 400,
            y: 50 + row * 320,
          });
        });
      }

      prevTableIdsRef.current = currentTableIds;
      setPositions(newPositions);

      // 使用 setTimeout 避免在渲染期间更新父组件状态
      setTimeout(() => {
        onPositionsChangeRef.current?.(newPositions);
      }, 0);
    }
  }, [currentTableIds, schemaConfig.tables]);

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

  // 节点拖拽结束时保存位置（更新 state 并通知父组件）
  const onNodeDragStop = useCallback(
    (_: React.MouseEvent, node: Node) => {
      setPositions((prev) => {
        const next = new Map(prev);
        next.set(node.id, node.position);
        // 使用 setTimeout 延迟通知父组件，避免在 setState 回调中直接调用导致渲染期间更新
        setTimeout(() => {
          onPositionsChangeRef.current?.(next);
        }, 0);
        return next;
      });
    },
    [] // 使用 ref 访问回调，无需依赖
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
    // 使用 setTimeout 通知父组件，保持一致性
    setTimeout(() => {
      onPositionsChangeRef.current?.(newPositions);
      fitView({ padding: 0.1 });
    }, 0);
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
        nodeTypes={NODE_TYPES}
        edgeTypes={EDGE_TYPES}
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

        {/* 图例 - 放在右下角避免与 Controls 重叠 */}
        <Panel position="bottom-right">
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

      {/* 全局样式：确保关系编辑浮层显示在表节点之上 */}
      <style>{`
        /* EdgeLabelRenderer 中的元素需要更高的 z-index */
        .react-flow__edgelabel-renderer {
          z-index: 1000 !important;
        }
        /* Cloudscape Popover 容器需要最高的 z-index */
        [data-awsui-popover-container] {
          z-index: 9999 !important;
        }
        /* 确保 Popover dropdown 也在最上层 */
        .awsui-polaris-dark-mode [data-awsui-popover-container],
        body [data-awsui-popover-container] {
          z-index: 9999 !important;
        }
      `}</style>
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
