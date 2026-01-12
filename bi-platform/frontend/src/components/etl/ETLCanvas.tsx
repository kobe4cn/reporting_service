/**
 * ETL 画布组件
 * 提供可视化的 ETL 流程设计器，支持节点拖拽、连接线绘制、缩放平移等功能
 */

import React, {
  useCallback,
  useState,
  useRef,
  useMemo,
  useEffect,
} from 'react';
import {
  DndContext,
  DragEndEvent,
  DragStartEvent,
  DragMoveEvent,
  useDraggable,
  useDroppable,
  DragOverlay,
  PointerSensor,
  useSensor,
  useSensors,
  Modifier,
} from '@dnd-kit/core';
import { Box, Icon, SpaceBetween, Button } from '@cloudscape-design/components';
import type {
  ETLNode,
  ETLEdge,
  ETLNodeType,
  NodePort,
  ETLNodeDefinition,
} from '@/types';

// ============================================================================
// 类型定义
// ============================================================================

/** 画布视图状态 */
interface ViewState {
  zoom: number;
  panX: number;
  panY: number;
}

/** 连接线绘制状态 */
interface ConnectionDraft {
  sourceNodeId: string;
  sourcePortId: string;
  sourcePosition: { x: number; y: number };
  currentPosition: { x: number; y: number };
}

/** 节点变更事件 */
export interface NodesChangeEvent {
  type: 'add' | 'remove' | 'update' | 'move';
  nodeId?: string;
  node?: ETLNode;
  position?: { x: number; y: number };
}

/** 连接线变更事件 */
export interface EdgesChangeEvent {
  type: 'add' | 'remove';
  edgeId?: string;
  edge?: ETLEdge;
}

/** ETL 画布 Props */
export interface ETLCanvasProps {
  nodes: ETLNode[];
  edges: ETLEdge[];
  onNodesChange: (event: NodesChangeEvent) => void;
  onEdgesChange: (event: EdgesChangeEvent) => void;
  onNodeSelect: (nodeId: string | null) => void;
  selectedNodeId: string | null;
  nodeDefinitions?: ETLNodeDefinition[];
  readOnly?: boolean;
}

// ============================================================================
// 常量
// ============================================================================

const MIN_ZOOM = 0.25;
const MAX_ZOOM = 2;
const ZOOM_STEP = 0.1;
const NODE_WIDTH = 180;
const NODE_HEIGHT = 80;
const PORT_RADIUS = 8;
const GRID_SIZE = 20;

/** 节点类型对应的图标 */
const NODE_ICONS: Record<ETLNodeType, string> = {
  source: 'upload',
  transform: 'edit',
  filter: 'filter',
  aggregate: 'view-vertical',
  join: 'share',
  union: 'group-resources',
  split: 'call-split',
  lookup: 'search',
  sort: 'sort',
  deduplicate: 'copy',
  expression: 'script',
  script: 'code',
  destination: 'download',
  custom: 'settings',
};

/** 节点类型对应的颜色 */
const NODE_COLORS: Record<ETLNodeType, string> = {
  source: '#52c41a',
  transform: '#1890ff',
  filter: '#1890ff',
  aggregate: '#1890ff',
  join: '#722ed1',
  union: '#722ed1',
  split: '#eb2f96',
  lookup: '#722ed1',
  sort: '#1890ff',
  deduplicate: '#1890ff',
  expression: '#fa8c16',
  script: '#fa8c16',
  destination: '#f5222d',
  custom: '#8c8c8c',
};

// ============================================================================
// 辅助组件：可拖拽节点
// ============================================================================

interface DraggableNodeProps {
  node: ETLNode;
  isSelected: boolean;
  onSelect: (nodeId: string) => void;
  onPortMouseDown: (
    nodeId: string,
    portId: string,
    portType: 'input' | 'output',
    position: { x: number; y: number }
  ) => void;
  onDelete: (nodeId: string) => void;
  readOnly: boolean;
  viewState: ViewState;
}

const DraggableNode: React.FC<DraggableNodeProps> = ({
  node,
  isSelected,
  onSelect,
  onPortMouseDown,
  onDelete,
  readOnly,
  viewState,
}) => {
  const { attributes, listeners, setNodeRef, transform, isDragging } =
    useDraggable({
      id: `node-${node.id}`,
      data: { type: 'canvas-node', node },
      disabled: readOnly,
    });

  const nodeRef = useRef<HTMLDivElement>(null);

  // 计算节点在画布上的实际位置
  const style: React.CSSProperties = {
    position: 'absolute',
    left: node.position.x,
    top: node.position.y,
    width: NODE_WIDTH,
    height: NODE_HEIGHT,
    transform: transform
      ? `translate(${transform.x / viewState.zoom}px, ${transform.y / viewState.zoom}px)`
      : undefined,
    zIndex: isDragging ? 1000 : isSelected ? 100 : 1,
    cursor: readOnly ? 'default' : 'grab',
    userSelect: 'none',
  };

  const handleClick = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      onSelect(node.id);
    },
    [node.id, onSelect]
  );

  const handleDelete = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      onDelete(node.id);
    },
    [node.id, onDelete]
  );

  // 计算端口位置
  const getPortPosition = useCallback(
    (port: NodePort, index: number, total: number): { x: number; y: number } => {
      if (port.type === 'input') {
        // 输入端口在左侧
        const spacing = NODE_HEIGHT / (total + 1);
        return { x: 0, y: spacing * (index + 1) };
      } else {
        // 输出端口在右侧
        const spacing = NODE_HEIGHT / (total + 1);
        return { x: NODE_WIDTH, y: spacing * (index + 1) };
      }
    },
    []
  );

  const handlePortMouseDown = useCallback(
    (
      e: React.MouseEvent,
      portId: string,
      portType: 'input' | 'output',
      portPosition: { x: number; y: number }
    ) => {
      e.stopPropagation();
      e.preventDefault();

      // 计算端口在画布坐标系中的绝对位置
      const absolutePosition = {
        x: node.position.x + portPosition.x,
        y: node.position.y + portPosition.y,
      };

      onPortMouseDown(node.id, portId, portType, absolutePosition);
    },
    [node.id, node.position, onPortMouseDown]
  );

  const color = NODE_COLORS[node.type] || '#8c8c8c';
  const iconName = NODE_ICONS[node.type] || 'settings';

  return (
    <div
      ref={(el) => {
        setNodeRef(el);
        (nodeRef as React.MutableRefObject<HTMLDivElement | null>).current = el;
      }}
      style={style}
      onClick={handleClick}
      {...attributes}
      {...listeners}
    >
      {/* 节点主体 */}
      <div
        style={{
          width: '100%',
          height: '100%',
          backgroundColor: '#ffffff',
          border: `2px solid ${isSelected ? '#0972d3' : color}`,
          borderRadius: 8,
          boxShadow: isSelected
            ? '0 0 0 3px rgba(9, 114, 211, 0.2)'
            : '0 2px 8px rgba(0, 0, 0, 0.1)',
          overflow: 'hidden',
          transition: 'box-shadow 0.2s, border-color 0.2s',
        }}
      >
        {/* 节点头部 */}
        <div
          style={{
            height: 28,
            backgroundColor: color,
            padding: '4px 8px',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
          }}
        >
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: 6,
              color: '#fff',
              fontSize: 12,
              fontWeight: 500,
            }}
          >
            <Icon name={iconName as any} size="small" />
            <span>{node.name}</span>
          </div>
          {!readOnly && isSelected && (
            <button
              onClick={handleDelete}
              style={{
                background: 'none',
                border: 'none',
                color: '#fff',
                cursor: 'pointer',
                padding: 2,
                display: 'flex',
                alignItems: 'center',
                opacity: 0.8,
              }}
              title="删除节点"
            >
              <Icon name="close" size="small" />
            </button>
          )}
        </div>

        {/* 节点内容 */}
        <div
          style={{
            padding: '8px',
            fontSize: 11,
            color: '#5f6b7a',
            overflow: 'hidden',
            textOverflow: 'ellipsis',
            whiteSpace: 'nowrap',
          }}
        >
          {node.description || getNodeTypeLabel(node.type)}
        </div>

        {/* 状态指示器 */}
        {node.status && node.status !== 'idle' && (
          <div
            style={{
              position: 'absolute',
              bottom: 8,
              right: 8,
              width: 8,
              height: 8,
              borderRadius: '50%',
              backgroundColor:
                node.status === 'running'
                  ? '#1890ff'
                  : node.status === 'success'
                    ? '#52c41a'
                    : node.status === 'error'
                      ? '#f5222d'
                      : '#faad14',
            }}
          />
        )}
      </div>

      {/* 输入端口 */}
      {node.inputPorts.map((port, index) => {
        const pos = getPortPosition(port, index, node.inputPorts.length);
        return (
          <div
            key={port.id}
            onMouseDown={(e) => handlePortMouseDown(e, port.id, 'input', pos)}
            style={{
              position: 'absolute',
              left: pos.x - PORT_RADIUS,
              top: pos.y - PORT_RADIUS,
              width: PORT_RADIUS * 2,
              height: PORT_RADIUS * 2,
              borderRadius: '50%',
              backgroundColor: '#fff',
              border: '2px solid #8c8c8c',
              cursor: readOnly ? 'default' : 'crosshair',
              zIndex: 10,
              transition: 'transform 0.1s',
            }}
            title={port.name}
            onMouseEnter={(e) => {
              if (!readOnly) {
                (e.target as HTMLElement).style.transform = 'scale(1.2)';
              }
            }}
            onMouseLeave={(e) => {
              (e.target as HTMLElement).style.transform = 'scale(1)';
            }}
          />
        );
      })}

      {/* 输出端口 */}
      {node.outputPorts.map((port, index) => {
        const pos = getPortPosition(port, index, node.outputPorts.length);
        return (
          <div
            key={port.id}
            onMouseDown={(e) => handlePortMouseDown(e, port.id, 'output', pos)}
            style={{
              position: 'absolute',
              left: pos.x - PORT_RADIUS,
              top: pos.y - PORT_RADIUS,
              width: PORT_RADIUS * 2,
              height: PORT_RADIUS * 2,
              borderRadius: '50%',
              backgroundColor: color,
              border: '2px solid ' + color,
              cursor: readOnly ? 'default' : 'crosshair',
              zIndex: 10,
              transition: 'transform 0.1s',
            }}
            title={port.name}
            onMouseEnter={(e) => {
              if (!readOnly) {
                (e.target as HTMLElement).style.transform = 'scale(1.2)';
              }
            }}
            onMouseLeave={(e) => {
              (e.target as HTMLElement).style.transform = 'scale(1)';
            }}
          />
        );
      })}
    </div>
  );
};

// ============================================================================
// 辅助函数
// ============================================================================

/** 获取节点类型标签 */
function getNodeTypeLabel(type: ETLNodeType): string {
  const labels: Record<ETLNodeType, string> = {
    source: '数据源',
    transform: '字段转换',
    filter: '数据过滤',
    aggregate: '聚合计算',
    join: '数据联接',
    union: '数据合并',
    split: '条件分支',
    lookup: '维表查找',
    sort: '数据排序',
    deduplicate: '数据去重',
    expression: '表达式计算',
    script: '脚本处理',
    destination: '数据目标',
    custom: '自定义节点',
  };
  return labels[type] || type;
}

/** 计算贝塞尔曲线路径 */
function calculateEdgePath(
  sourceX: number,
  sourceY: number,
  targetX: number,
  targetY: number
): string {
  const dx = targetX - sourceX;
  const controlOffset = Math.min(Math.abs(dx) * 0.5, 100);

  return `M ${sourceX} ${sourceY}
          C ${sourceX + controlOffset} ${sourceY},
            ${targetX - controlOffset} ${targetY},
            ${targetX} ${targetY}`;
}

/** 获取节点端口的绝对位置 */
function getPortAbsolutePosition(
  node: ETLNode,
  portId: string,
  portType: 'input' | 'output'
): { x: number; y: number } {
  const ports = portType === 'input' ? node.inputPorts : node.outputPorts;
  const portIndex = ports.findIndex((p) => p.id === portId);
  const total = ports.length;
  const spacing = NODE_HEIGHT / (total + 1);

  return {
    x: node.position.x + (portType === 'input' ? 0 : NODE_WIDTH),
    y: node.position.y + spacing * (portIndex + 1),
  };
}

// ============================================================================
// 连接线组件
// ============================================================================

interface EdgeProps {
  edge: ETLEdge;
  sourceNode: ETLNode;
  targetNode: ETLNode;
  isSelected: boolean;
  onSelect: (edgeId: string) => void;
  onDelete: (edgeId: string) => void;
  readOnly: boolean;
}

const Edge: React.FC<EdgeProps> = ({
  edge,
  sourceNode,
  targetNode,
  isSelected,
  onSelect,
  onDelete,
  readOnly,
}) => {
  const sourcePos = getPortAbsolutePosition(
    sourceNode,
    edge.sourcePortId,
    'output'
  );
  const targetPos = getPortAbsolutePosition(
    targetNode,
    edge.targetPortId,
    'input'
  );

  const path = calculateEdgePath(
    sourcePos.x,
    sourcePos.y,
    targetPos.x,
    targetPos.y
  );

  const color = edge.style?.color || '#8c8c8c';
  const strokeWidth = edge.style?.strokeWidth || 2;

  const handleClick = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      onSelect(edge.id);
    },
    [edge.id, onSelect]
  );

  const handleDelete = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      onDelete(edge.id);
    },
    [edge.id, onDelete]
  );

  return (
    <g onClick={handleClick} style={{ cursor: 'pointer' }}>
      {/* 不可见的宽路径用于更容易点击 */}
      <path
        d={path}
        fill="none"
        stroke="transparent"
        strokeWidth={20}
      />
      {/* 可见路径 */}
      <path
        d={path}
        fill="none"
        stroke={isSelected ? '#0972d3' : color}
        strokeWidth={isSelected ? strokeWidth + 1 : strokeWidth}
        strokeLinecap="round"
        style={{
          transition: 'stroke 0.2s, stroke-width 0.2s',
        }}
      />
      {/* 动画效果 */}
      {edge.style?.animated && (
        <path
          d={path}
          fill="none"
          stroke={color}
          strokeWidth={strokeWidth}
          strokeDasharray="5 5"
          strokeLinecap="round"
        >
          <animate
            attributeName="stroke-dashoffset"
            from="10"
            to="0"
            dur="0.5s"
            repeatCount="indefinite"
          />
        </path>
      )}
      {/* 删除按钮 */}
      {isSelected && !readOnly && (
        <g
          transform={`translate(${(sourcePos.x + targetPos.x) / 2}, ${(sourcePos.y + targetPos.y) / 2})`}
          onClick={handleDelete}
          style={{ cursor: 'pointer' }}
        >
          <circle r="10" fill="#f5222d" />
          <text
            textAnchor="middle"
            dominantBaseline="central"
            fill="#fff"
            fontSize="14"
            fontWeight="bold"
          >
            ×
          </text>
        </g>
      )}
    </g>
  );
};

// ============================================================================
// 主组件：ETL 画布
// ============================================================================

export const ETLCanvas: React.FC<ETLCanvasProps> = ({
  nodes,
  edges,
  onNodesChange,
  onEdgesChange,
  onNodeSelect,
  selectedNodeId,
  readOnly = false,
}) => {
  const containerRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLDivElement>(null);

  // 视图状态：缩放和平移
  const [viewState, setViewState] = useState<ViewState>({
    zoom: 1,
    panX: 0,
    panY: 0,
  });

  // 连接线绘制状态
  const [connectionDraft, setConnectionDraft] = useState<ConnectionDraft | null>(
    null
  );

  // 选中的连接线
  const [selectedEdgeId, setSelectedEdgeId] = useState<string | null>(null);

  // 是否正在平移
  const [isPanning, setIsPanning] = useState(false);
  const panStartRef = useRef<{ x: number; y: number; panX: number; panY: number } | null>(null);

  // 配置拖拽传感器
  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: {
        distance: 5,
      },
    })
  );

  // Droppable 区域
  const { setNodeRef: setDroppableRef, isOver } = useDroppable({
    id: 'etl-canvas',
  });

  // 计算画布边界
  const canvasBounds = useMemo(() => {
    if (nodes.length === 0) {
      return { minX: 0, minY: 0, maxX: 1200, maxY: 800 };
    }

    let minX = Infinity,
      minY = Infinity,
      maxX = -Infinity,
      maxY = -Infinity;

    nodes.forEach((node) => {
      minX = Math.min(minX, node.position.x);
      minY = Math.min(minY, node.position.y);
      maxX = Math.max(maxX, node.position.x + NODE_WIDTH);
      maxY = Math.max(maxY, node.position.y + NODE_HEIGHT);
    });

    // 添加边距
    return {
      minX: minX - 100,
      minY: minY - 100,
      maxX: maxX + 100,
      maxY: maxY + 100,
    };
  }, [nodes]);

  // 缩放处理
  const handleZoom = useCallback((delta: number) => {
    setViewState((prev) => ({
      ...prev,
      zoom: Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, prev.zoom + delta)),
    }));
  }, []);

  // 鼠标滚轮缩放
  const handleWheel = useCallback(
    (e: React.WheelEvent) => {
      if (e.ctrlKey || e.metaKey) {
        e.preventDefault();
        const delta = e.deltaY > 0 ? -ZOOM_STEP : ZOOM_STEP;
        handleZoom(delta);
      }
    },
    [handleZoom]
  );

  // 平移开始
  const handlePanStart = useCallback(
    (e: React.MouseEvent) => {
      // 仅在空白区域或按住空格键时允许平移
      if (e.button === 1 || (e.button === 0 && e.target === canvasRef.current)) {
        e.preventDefault();
        setIsPanning(true);
        panStartRef.current = {
          x: e.clientX,
          y: e.clientY,
          panX: viewState.panX,
          panY: viewState.panY,
        };
      }
    },
    [viewState.panX, viewState.panY]
  );

  // 平移移动
  const handlePanMove = useCallback(
    (e: React.MouseEvent) => {
      if (isPanning && panStartRef.current) {
        const dx = e.clientX - panStartRef.current.x;
        const dy = e.clientY - panStartRef.current.y;
        setViewState((prev) => ({
          ...prev,
          panX: panStartRef.current!.panX + dx,
          panY: panStartRef.current!.panY + dy,
        }));
      }

      // 更新连接线绘制位置
      if (connectionDraft && containerRef.current) {
        const rect = containerRef.current.getBoundingClientRect();
        const x = (e.clientX - rect.left - viewState.panX) / viewState.zoom;
        const y = (e.clientY - rect.top - viewState.panY) / viewState.zoom;
        setConnectionDraft((prev) =>
          prev ? { ...prev, currentPosition: { x, y } } : null
        );
      }
    },
    [isPanning, connectionDraft, viewState.panX, viewState.panY, viewState.zoom]
  );

  // 平移结束
  const handlePanEnd = useCallback(() => {
    setIsPanning(false);
    panStartRef.current = null;
  }, []);

  // 点击画布空白区域
  const handleCanvasClick = useCallback(
    (e: React.MouseEvent) => {
      if (e.target === canvasRef.current) {
        onNodeSelect(null);
        setSelectedEdgeId(null);
      }
    },
    [onNodeSelect]
  );

  // 端口鼠标按下处理（开始连接）
  const handlePortMouseDown = useCallback(
    (
      nodeId: string,
      portId: string,
      portType: 'input' | 'output',
      position: { x: number; y: number }
    ) => {
      if (readOnly) return;

      // 只允许从输出端口开始连接
      if (portType === 'output') {
        setConnectionDraft({
          sourceNodeId: nodeId,
          sourcePortId: portId,
          sourcePosition: position,
          currentPosition: position,
        });
      }
    },
    [readOnly]
  );

  // 鼠标释放处理（完成连接）
  const handleMouseUp = useCallback(
    (e: React.MouseEvent) => {
      if (connectionDraft && containerRef.current) {
        // 检查是否释放在某个输入端口上
        const target = e.target as HTMLElement;
        const portElement = target.closest('[data-port-id]');

        if (portElement) {
          const targetNodeId = portElement.getAttribute('data-node-id');
          const targetPortId = portElement.getAttribute('data-port-id');
          const targetPortType = portElement.getAttribute('data-port-type');

          if (
            targetNodeId &&
            targetPortId &&
            targetPortType === 'input' &&
            targetNodeId !== connectionDraft.sourceNodeId
          ) {
            // 检查是否已存在相同连接
            const existingEdge = edges.find(
              (e) =>
                e.sourceNodeId === connectionDraft.sourceNodeId &&
                e.sourcePortId === connectionDraft.sourcePortId &&
                e.targetNodeId === targetNodeId &&
                e.targetPortId === targetPortId
            );

            if (!existingEdge) {
              // 创建新连接
              const newEdge: ETLEdge = {
                id: `edge-${Date.now()}`,
                sourceNodeId: connectionDraft.sourceNodeId,
                sourcePortId: connectionDraft.sourcePortId,
                targetNodeId,
                targetPortId,
              };
              onEdgesChange({ type: 'add', edge: newEdge });
            }
          }
        }
      }

      setConnectionDraft(null);
    },
    [connectionDraft, edges, onEdgesChange]
  );

  // 全局鼠标事件监听
  useEffect(() => {
    const handleGlobalMouseUp = () => {
      setConnectionDraft(null);
      setIsPanning(false);
      panStartRef.current = null;
    };

    window.addEventListener('mouseup', handleGlobalMouseUp);
    return () => window.removeEventListener('mouseup', handleGlobalMouseUp);
  }, []);

  // 拖拽处理
  const handleDragEnd = useCallback(
    (event: DragEndEvent) => {
      const { active, over, delta } = event;
      const activeData = active.data.current;

      if (!activeData) return;

      // 从调色板拖入新节点
      if (activeData.type === 'palette-node' && over?.id === 'etl-canvas') {
        const definition = activeData.definition as ETLNodeDefinition;
        const containerRect = containerRef.current?.getBoundingClientRect();

        if (containerRect) {
          // 计算放置位置（考虑缩放和平移）
          const dropX =
            (event.activatorEvent as MouseEvent).clientX -
            containerRect.left -
            viewState.panX;
          const dropY =
            (event.activatorEvent as MouseEvent).clientY -
            containerRect.top -
            viewState.panY;

          const position = {
            x: Math.round((dropX / viewState.zoom - NODE_WIDTH / 2) / GRID_SIZE) * GRID_SIZE,
            y: Math.round((dropY / viewState.zoom - NODE_HEIGHT / 2) / GRID_SIZE) * GRID_SIZE,
          };

          // 创建新节点
          const newNode: ETLNode = {
            id: `node-${Date.now()}`,
            type: definition.type,
            name: definition.name,
            description: definition.description,
            position,
            config: { ...definition.defaultConfig },
            inputPorts: definition.inputPorts.map((p, i) => ({
              ...p,
              id: `${definition.type}-input-${i}`,
            })),
            outputPorts: definition.outputPorts.map((p, i) => ({
              ...p,
              id: `${definition.type}-output-${i}`,
            })),
          };

          onNodesChange({ type: 'add', node: newNode });
          onNodeSelect(newNode.id);
        }
      }

      // 画布内移动节点
      if (activeData.type === 'canvas-node' && delta) {
        const node = activeData.node as ETLNode;
        const newPosition = {
          x: Math.round((node.position.x + delta.x / viewState.zoom) / GRID_SIZE) * GRID_SIZE,
          y: Math.round((node.position.y + delta.y / viewState.zoom) / GRID_SIZE) * GRID_SIZE,
        };

        onNodesChange({
          type: 'move',
          nodeId: node.id,
          position: newPosition,
        });
      }
    },
    [onNodesChange, onNodeSelect, viewState]
  );

  // 删除节点
  const handleDeleteNode = useCallback(
    (nodeId: string) => {
      // 删除相关连接线
      edges
        .filter((e) => e.sourceNodeId === nodeId || e.targetNodeId === nodeId)
        .forEach((e) => onEdgesChange({ type: 'remove', edgeId: e.id }));

      // 删除节点
      onNodesChange({ type: 'remove', nodeId });

      if (selectedNodeId === nodeId) {
        onNodeSelect(null);
      }
    },
    [edges, onEdgesChange, onNodesChange, selectedNodeId, onNodeSelect]
  );

  // 删除连接线
  const handleDeleteEdge = useCallback(
    (edgeId: string) => {
      onEdgesChange({ type: 'remove', edgeId });
      setSelectedEdgeId(null);
    },
    [onEdgesChange]
  );

  // 选择节点
  const handleSelectNode = useCallback(
    (nodeId: string) => {
      onNodeSelect(nodeId);
      setSelectedEdgeId(null);
    },
    [onNodeSelect]
  );

  // 选择连接线
  const handleSelectEdge = useCallback((edgeId: string) => {
    setSelectedEdgeId(edgeId);
    onNodeSelect(null);
  }, [onNodeSelect]);

  // 重置视图
  const handleResetView = useCallback(() => {
    setViewState({ zoom: 1, panX: 0, panY: 0 });
  }, []);

  // 适应画布
  const handleFitView = useCallback(() => {
    if (!containerRef.current || nodes.length === 0) return;

    const containerRect = containerRef.current.getBoundingClientRect();
    const width = canvasBounds.maxX - canvasBounds.minX;
    const height = canvasBounds.maxY - canvasBounds.minY;

    const scaleX = (containerRect.width - 100) / width;
    const scaleY = (containerRect.height - 100) / height;
    const scale = Math.min(scaleX, scaleY, 1);

    const panX = (containerRect.width - width * scale) / 2 - canvasBounds.minX * scale;
    const panY = (containerRect.height - height * scale) / 2 - canvasBounds.minY * scale;

    setViewState({ zoom: scale, panX, panY });
  }, [nodes.length, canvasBounds]);

  // 键盘快捷键
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (readOnly) return;

      // Delete 或 Backspace 删除选中项
      if (e.key === 'Delete' || e.key === 'Backspace') {
        if (selectedNodeId) {
          handleDeleteNode(selectedNodeId);
        } else if (selectedEdgeId) {
          handleDeleteEdge(selectedEdgeId);
        }
      }

      // Escape 取消选择
      if (e.key === 'Escape') {
        onNodeSelect(null);
        setSelectedEdgeId(null);
        setConnectionDraft(null);
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [
    readOnly,
    selectedNodeId,
    selectedEdgeId,
    handleDeleteNode,
    handleDeleteEdge,
    onNodeSelect,
  ]);

  // 根据 ID 获取节点
  const getNodeById = useCallback(
    (nodeId: string): ETLNode | undefined => {
      return nodes.find((n) => n.id === nodeId);
    },
    [nodes]
  );

  // 渲染网格背景
  const renderGrid = useMemo(() => {
    const gridPattern = `
      <pattern id="grid" width="${GRID_SIZE}" height="${GRID_SIZE}" patternUnits="userSpaceOnUse">
        <path d="M ${GRID_SIZE} 0 L 0 0 0 ${GRID_SIZE}"
              fill="none" stroke="#e8e8e8" stroke-width="0.5"/>
      </pattern>
      <pattern id="grid-large" width="${GRID_SIZE * 5}" height="${GRID_SIZE * 5}" patternUnits="userSpaceOnUse">
        <rect width="${GRID_SIZE * 5}" height="${GRID_SIZE * 5}" fill="url(#grid)"/>
        <path d="M ${GRID_SIZE * 5} 0 L 0 0 0 ${GRID_SIZE * 5}"
              fill="none" stroke="#d9d9d9" stroke-width="1"/>
      </pattern>
    `;

    return (
      <svg
        style={{
          position: 'absolute',
          width: '100%',
          height: '100%',
          pointerEvents: 'none',
        }}
      >
        <defs dangerouslySetInnerHTML={{ __html: gridPattern }} />
        <rect width="100%" height="100%" fill="url(#grid-large)" />
      </svg>
    );
  }, []);

  return (
    <DndContext
      sensors={sensors}
      onDragEnd={handleDragEnd}
    >
      <div
        ref={containerRef}
        style={{
          position: 'relative',
          width: '100%',
          height: '100%',
          overflow: 'hidden',
          backgroundColor: '#fafafa',
          borderRadius: 8,
          border: isOver ? '2px dashed #0972d3' : '1px solid #d9d9d9',
        }}
        onWheel={handleWheel}
        onMouseDown={handlePanStart}
        onMouseMove={handlePanMove}
        onMouseUp={(e) => {
          handlePanEnd();
          handleMouseUp(e);
        }}
        onMouseLeave={handlePanEnd}
      >
        {/* 工具栏 */}
        <div
          style={{
            position: 'absolute',
            top: 12,
            right: 12,
            zIndex: 100,
            display: 'flex',
            gap: 8,
            backgroundColor: '#fff',
            padding: 8,
            borderRadius: 8,
            boxShadow: '0 2px 8px rgba(0, 0, 0, 0.1)',
          }}
        >
          <Button
            iconName="zoom-out"
            variant="icon"
            onClick={() => handleZoom(-ZOOM_STEP)}
            disabled={viewState.zoom <= MIN_ZOOM}
          />
          <span
            style={{
              display: 'flex',
              alignItems: 'center',
              minWidth: 50,
              justifyContent: 'center',
              fontSize: 12,
            }}
          >
            {Math.round(viewState.zoom * 100)}%
          </span>
          <Button
            iconName="zoom-in"
            variant="icon"
            onClick={() => handleZoom(ZOOM_STEP)}
            disabled={viewState.zoom >= MAX_ZOOM}
          />
          <div style={{ width: 1, backgroundColor: '#d9d9d9' }} />
          <Button
            iconName="view-full"
            variant="icon"
            onClick={handleFitView}
            ariaLabel="适应画布"
          />
          <Button
            iconName="refresh"
            variant="icon"
            onClick={handleResetView}
            ariaLabel="重置视图"
          />
        </div>

        {/* 画布内容 */}
        <div
          ref={(el) => {
            setDroppableRef(el);
            (canvasRef as React.MutableRefObject<HTMLDivElement | null>).current = el;
          }}
          style={{
            position: 'absolute',
            width: 4000,
            height: 4000,
            transform: `translate(${viewState.panX}px, ${viewState.panY}px) scale(${viewState.zoom})`,
            transformOrigin: '0 0',
            cursor: isPanning ? 'grabbing' : 'default',
          }}
          onClick={handleCanvasClick}
        >
          {/* 网格背景 */}
          {renderGrid}

          {/* 连接线层 */}
          <svg
            style={{
              position: 'absolute',
              width: '100%',
              height: '100%',
              pointerEvents: 'none',
              overflow: 'visible',
            }}
          >
            <g style={{ pointerEvents: 'auto' }}>
              {/* 已有连接线 */}
              {edges.map((edge) => {
                const sourceNode = getNodeById(edge.sourceNodeId);
                const targetNode = getNodeById(edge.targetNodeId);

                if (!sourceNode || !targetNode) return null;

                return (
                  <Edge
                    key={edge.id}
                    edge={edge}
                    sourceNode={sourceNode}
                    targetNode={targetNode}
                    isSelected={selectedEdgeId === edge.id}
                    onSelect={handleSelectEdge}
                    onDelete={handleDeleteEdge}
                    readOnly={readOnly}
                  />
                );
              })}

              {/* 正在绘制的连接线 */}
              {connectionDraft && (
                <path
                  d={calculateEdgePath(
                    connectionDraft.sourcePosition.x,
                    connectionDraft.sourcePosition.y,
                    connectionDraft.currentPosition.x,
                    connectionDraft.currentPosition.y
                  )}
                  fill="none"
                  stroke="#0972d3"
                  strokeWidth={2}
                  strokeDasharray="5 5"
                  strokeLinecap="round"
                />
              )}
            </g>
          </svg>

          {/* 节点层 */}
          {nodes.map((node) => (
            <DraggableNode
              key={node.id}
              node={node}
              isSelected={selectedNodeId === node.id}
              onSelect={handleSelectNode}
              onPortMouseDown={handlePortMouseDown}
              onDelete={handleDeleteNode}
              readOnly={readOnly}
              viewState={viewState}
            />
          ))}
        </div>

        {/* 空状态提示 */}
        {nodes.length === 0 && (
          <div
            style={{
              position: 'absolute',
              top: '50%',
              left: '50%',
              transform: 'translate(-50%, -50%)',
              textAlign: 'center',
              color: '#8c8c8c',
              pointerEvents: 'none',
            }}
          >
            <div style={{ fontSize: 48, marginBottom: 16 }}>
              <Icon name="status-pending" size="big" />
            </div>
            <div style={{ fontSize: 16, fontWeight: 500 }}>
              {readOnly ? '暂无节点' : '从左侧拖拽节点到这里'}
            </div>
            <div style={{ fontSize: 14, marginTop: 8, color: '#bfbfbf' }}>
              {readOnly
                ? '当前流程为空'
                : '或点击节点类型添加到画布'}
            </div>
          </div>
        )}

        {/* 小地图（可选功能，预留） */}
        {/* <Minimap nodes={nodes} viewState={viewState} /> */}
      </div>
    </DndContext>
  );
};

export default ETLCanvas;
