/**
 * 执行计划树形视图组件
 *
 * 使用层级树形结构可视化展示执行计划。支持节点展开/折叠、选中高亮、
 * 性能瓶颈标识等功能。采用纯 CSS 实现树形连线，不依赖额外的图形库。
 */

import React, { useState, useCallback, useMemo, useRef } from 'react';
import {
  Box,
  SpaceBetween,
  Button,
  Toggle,
  Container,
  Header,
  Alert,
} from '@cloudscape-design/components';
import type { ExecutionPlanNode, ExecutionPlan } from '../../types';
import { isBottleneckNode } from '../../types';
import { PlanNode } from './PlanNode';

// ============================================================================
// 类型定义
// ============================================================================

interface PlanTreeViewProps {
  /** 执行计划数据 */
  plan: ExecutionPlan;
  /** 选中的节点 ID */
  selectedNodeId?: string;
  /** 节点选中回调 */
  onNodeSelect?: (node: ExecutionPlanNode) => void;
  /** 是否仅显示瓶颈节点路径 */
  showOnlyBottlenecks?: boolean;
  /** 容器高度 */
  height?: string;
}

interface TreeNodeProps {
  node: ExecutionPlanNode;
  totalCost: number;
  depth: number;
  isLast: boolean;
  selectedNodeId?: string;
  onNodeSelect?: (node: ExecutionPlanNode) => void;
  expandedNodes: Set<string>;
  onToggleExpand: (nodeId: string) => void;
  showOnlyBottlenecks: boolean;
  ancestorPath: boolean[];
}

// ============================================================================
// 样式常量
// ============================================================================

const TREE_STYLES = {
  nodeGap: 16,
  lineWidth: 2,
  lineColor: '#d9d9d9',
  bottleneckLineColor: '#fa541c',
  indentWidth: 40,
} as const;

// ============================================================================
// 树形节点组件
// ============================================================================

const TreeNode: React.FC<TreeNodeProps> = ({
  node,
  totalCost,
  depth,
  isLast,
  selectedNodeId,
  onNodeSelect,
  expandedNodes,
  onToggleExpand,
  showOnlyBottlenecks,
  ancestorPath,
}) => {
  const hasChildren = node.children.length > 0;
  const isExpanded = expandedNodes.has(node.id);
  const isSelected = node.id === selectedNodeId;
  const isBottleneck = isBottleneckNode(node, totalCost);

  // 计算当前节点路径是否包含瓶颈（用于过滤模式）
  const pathContainsBottleneck = useMemo(() => {
    const checkBottleneck = (n: ExecutionPlanNode): boolean => {
      if (isBottleneckNode(n, totalCost)) return true;
      return n.children.some(checkBottleneck);
    };
    return checkBottleneck(node);
  }, [node, totalCost]);

  // 在仅显示瓶颈模式下，隐藏不相关的节点
  if (showOnlyBottlenecks && !pathContainsBottleneck && !isBottleneck) {
    return null;
  }

  return (
    <div style={{ position: 'relative' }}>
      {/* 水平连线 */}
      {depth > 0 && (
        <div
          style={{
            position: 'absolute',
            left: -TREE_STYLES.indentWidth / 2,
            top: 20,
            width: TREE_STYLES.indentWidth / 2,
            height: TREE_STYLES.lineWidth,
            backgroundColor: isBottleneck ? TREE_STYLES.bottleneckLineColor : TREE_STYLES.lineColor,
          }}
        />
      )}

      {/* 垂直连线（到上方兄弟节点） */}
      {depth > 0 && (
        <div
          style={{
            position: 'absolute',
            left: -TREE_STYLES.indentWidth / 2,
            top: 0,
            width: TREE_STYLES.lineWidth,
            height: isLast ? 20 : '100%',
            backgroundColor: TREE_STYLES.lineColor,
          }}
        />
      )}

      {/* 节点内容 */}
      <div style={{ display: 'flex', alignItems: 'flex-start', gap: 8, marginBottom: TREE_STYLES.nodeGap }}>
        {/* 展开/折叠按钮 */}
        {hasChildren && (
          <Button
            variant="inline-icon"
            iconName={isExpanded ? 'treeview-collapse' : 'treeview-expand'}
            onClick={() => onToggleExpand(node.id)}
            ariaLabel={isExpanded ? '折叠' : '展开'}
          />
        )}
        {!hasChildren && <div style={{ width: 32 }} />}

        {/* 节点卡片 */}
        <PlanNode
          node={node}
          totalCost={totalCost}
          isSelected={isSelected}
          onClick={onNodeSelect}
          compact
        />
      </div>

      {/* 子节点 */}
      {hasChildren && isExpanded && (
        <div style={{ marginLeft: TREE_STYLES.indentWidth, position: 'relative' }}>
          {/* 垂直主干线 */}
          <div
            style={{
              position: 'absolute',
              left: -TREE_STYLES.indentWidth / 2,
              top: 0,
              width: TREE_STYLES.lineWidth,
              height: `calc(100% - ${TREE_STYLES.nodeGap}px)`,
              backgroundColor: TREE_STYLES.lineColor,
            }}
          />

          {node.children.map((child, index) => (
            <TreeNode
              key={child.id}
              node={child}
              totalCost={totalCost}
              depth={depth + 1}
              isLast={index === node.children.length - 1}
              selectedNodeId={selectedNodeId}
              onNodeSelect={onNodeSelect}
              expandedNodes={expandedNodes}
              onToggleExpand={onToggleExpand}
              showOnlyBottlenecks={showOnlyBottlenecks}
              ancestorPath={[...ancestorPath, !isLast]}
            />
          ))}
        </div>
      )}
    </div>
  );
};

// ============================================================================
// 主组件
// ============================================================================

export const PlanTreeView: React.FC<PlanTreeViewProps> = ({
  plan,
  selectedNodeId,
  onNodeSelect,
  showOnlyBottlenecks = false,
  height = '100%',
}) => {
  // 展开的节点集合
  const [expandedNodes, setExpandedNodes] = useState<Set<string>>(() => {
    // 默认展开所有节点
    const expanded = new Set<string>();
    const collectNodeIds = (node: ExecutionPlanNode) => {
      expanded.add(node.id);
      node.children.forEach(collectNodeIds);
    };
    collectNodeIds(plan.rootNode);
    return expanded;
  });

  // 仅显示瓶颈路径
  const [filterBottlenecks, setFilterBottlenecks] = useState(showOnlyBottlenecks);

  // 容器引用（用于缩放和平移）
  const containerRef = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState(1);
  const [position, setPosition] = useState({ x: 0, y: 0 });
  const [isDragging, setIsDragging] = useState(false);
  const [dragStart, setDragStart] = useState({ x: 0, y: 0 });

  // 切换节点展开状态
  const handleToggleExpand = useCallback((nodeId: string) => {
    setExpandedNodes(prev => {
      const next = new Set(prev);
      if (next.has(nodeId)) {
        next.delete(nodeId);
      } else {
        next.add(nodeId);
      }
      return next;
    });
  }, []);

  // 展开所有节点
  const handleExpandAll = useCallback(() => {
    const expanded = new Set<string>();
    const collectNodeIds = (node: ExecutionPlanNode) => {
      expanded.add(node.id);
      node.children.forEach(collectNodeIds);
    };
    collectNodeIds(plan.rootNode);
    setExpandedNodes(expanded);
  }, [plan.rootNode]);

  // 折叠所有节点
  const handleCollapseAll = useCallback(() => {
    setExpandedNodes(new Set([plan.rootNode.id]));
  }, [plan.rootNode.id]);

  // 重置视图
  const handleResetView = useCallback(() => {
    setScale(1);
    setPosition({ x: 0, y: 0 });
  }, []);

  // 缩放处理
  const handleWheel = useCallback((e: React.WheelEvent) => {
    if (e.ctrlKey || e.metaKey) {
      e.preventDefault();
      const delta = e.deltaY > 0 ? -0.1 : 0.1;
      setScale(prev => Math.min(2, Math.max(0.25, prev + delta)));
    }
  }, []);

  // 拖拽开始
  const handleMouseDown = useCallback((e: React.MouseEvent) => {
    if (e.button === 0 && (e.target as HTMLElement).closest('[data-tree-container]')) {
      setIsDragging(true);
      setDragStart({ x: e.clientX - position.x, y: e.clientY - position.y });
    }
  }, [position]);

  // 拖拽移动
  const handleMouseMove = useCallback((e: React.MouseEvent) => {
    if (isDragging) {
      setPosition({
        x: e.clientX - dragStart.x,
        y: e.clientY - dragStart.y,
      });
    }
  }, [isDragging, dragStart]);

  // 拖拽结束
  const handleMouseUp = useCallback(() => {
    setIsDragging(false);
  }, []);

  // 统计节点数量
  const nodeStats = useMemo(() => {
    let total = 0;
    let bottlenecks = 0;
    let seqScans = 0;

    const countNodes = (node: ExecutionPlanNode) => {
      total++;
      if (isBottleneckNode(node, plan.totalCost)) bottlenecks++;
      if (node.nodeType === 'SeqScan') seqScans++;
      node.children.forEach(countNodes);
    };
    countNodes(plan.rootNode);

    return { total, bottlenecks, seqScans };
  }, [plan]);

  return (
    <Container
      header={
        <Header
          variant="h3"
          description={`共 ${nodeStats.total} 个节点，${nodeStats.bottlenecks} 个瓶颈节点`}
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              <Toggle
                checked={filterBottlenecks}
                onChange={({ detail }) => setFilterBottlenecks(detail.checked)}
              >
                仅显示瓶颈路径
              </Toggle>
              <Button onClick={handleExpandAll} iconName="treeview-expand">
                展开全部
              </Button>
              <Button onClick={handleCollapseAll} iconName="treeview-collapse">
                折叠全部
              </Button>
              <Button onClick={handleResetView} iconName="undo">
                重置视图
              </Button>
            </SpaceBetween>
          }
        >
          执行计划树
        </Header>
      }
    >
      {/* 性能警告 */}
      {nodeStats.seqScans > 0 && (
        <Box margin={{ bottom: 'm' }}>
          <Alert type="warning">
            检测到 {nodeStats.seqScans} 个顺序扫描操作，可能影响查询性能。建议检查相关表的索引。
          </Alert>
        </Box>
      )}

      {/* 缩放提示 */}
      <Box variant="small" color="text-body-secondary" margin={{ bottom: 's' }}>
        提示：按住 Ctrl/Cmd + 鼠标滚轮缩放，拖拽移动视图。当前缩放：{(scale * 100).toFixed(0)}%
      </Box>

      {/* 树形视图容器 */}
      <div
        ref={containerRef}
        data-tree-container
        onWheel={handleWheel}
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
        style={{
          height,
          minHeight: 400,
          overflow: 'hidden',
          border: '1px solid #d9d9d9',
          borderRadius: 8,
          backgroundColor: '#fafafa',
          cursor: isDragging ? 'grabbing' : 'grab',
          position: 'relative',
        }}
      >
        <div
          style={{
            transform: `translate(${position.x}px, ${position.y}px) scale(${scale})`,
            transformOrigin: 'top left',
            padding: 24,
          }}
        >
          <TreeNode
            node={plan.rootNode}
            totalCost={plan.totalCost}
            depth={0}
            isLast
            selectedNodeId={selectedNodeId}
            onNodeSelect={onNodeSelect}
            expandedNodes={expandedNodes}
            onToggleExpand={handleToggleExpand}
            showOnlyBottlenecks={filterBottlenecks}
            ancestorPath={[]}
          />
        </div>
      </div>

      {/* 图例 */}
      <Box margin={{ top: 's' }}>
        <SpaceBetween direction="horizontal" size="l">
          <SpaceBetween direction="horizontal" size="xs">
            <div
              style={{
                width: 16,
                height: 16,
                backgroundColor: '#fff7e6',
                border: '2px solid #fa8c16',
                borderRadius: 4,
              }}
            />
            <Box variant="small">顺序扫描</Box>
          </SpaceBetween>
          <SpaceBetween direction="horizontal" size="xs">
            <div
              style={{
                width: 16,
                height: 16,
                backgroundColor: '#e6f7ff',
                border: '2px solid #1890ff',
                borderRadius: 4,
              }}
            />
            <Box variant="small">索引扫描</Box>
          </SpaceBetween>
          <SpaceBetween direction="horizontal" size="xs">
            <div
              style={{
                width: 16,
                height: 16,
                backgroundColor: '#f6ffed',
                border: '2px solid #52c41a',
                borderRadius: 4,
              }}
            />
            <Box variant="small">连接操作</Box>
          </SpaceBetween>
          <SpaceBetween direction="horizontal" size="xs">
            <div
              style={{
                width: 16,
                height: 16,
                backgroundColor: '#fff2e8',
                border: '2px solid #fa541c',
                borderRadius: 4,
              }}
            />
            <Box variant="small">性能瓶颈</Box>
          </SpaceBetween>
        </SpaceBetween>
      </Box>
    </Container>
  );
};

export default PlanTreeView;
