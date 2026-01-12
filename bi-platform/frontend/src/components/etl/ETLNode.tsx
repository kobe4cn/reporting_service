/**
 * ETL 节点组件
 *
 * 用于可视化 ETL 设计器中的数据流节点。
 * 支持显示节点图标、名称、状态、输入/输出端口，
 * 并根据节点类型应用不同的颜色主题。
 */

import React, { useMemo } from 'react';
import {
  Box,
  Icon,
  Badge,
  SpaceBetween,
  StatusIndicator,
} from '@cloudscape-design/components';
import type { IconProps } from '@cloudscape-design/components';
import type { ETLNode as ETLNodeType, ETLNodeType as NodeType, NodePort } from '@/types';
import { ETL_NODE_DEFINITIONS } from '@/types';

// ============================================================================
// 类型定义
// ============================================================================

export interface ETLNodeProps {
  /** ETL 节点数据 */
  node: ETLNodeType;
  /** 是否被选中 */
  isSelected?: boolean;
  /** 是否处于拖拽状态 */
  isDragging?: boolean;
  /** 节点点击回调 */
  onClick?: (node: ETLNodeType) => void;
  /** 节点双击回调（通常用于打开配置面板） */
  onDoubleClick?: (node: ETLNodeType) => void;
  /** 端口点击回调（用于创建连接） */
  onPortClick?: (node: ETLNodeType, port: NodePort) => void;
  /** 端口鼠标进入回调 */
  onPortMouseEnter?: (node: ETLNodeType, port: NodePort) => void;
  /** 端口鼠标离开回调 */
  onPortMouseLeave?: (node: ETLNodeType, port: NodePort) => void;
}

// ============================================================================
// 辅助函数
// ============================================================================

/**
 * 根据节点类型获取节点定义
 */
function getNodeDefinition(nodeType: NodeType) {
  return ETL_NODE_DEFINITIONS.find((def) => def.type === nodeType);
}

/**
 * 根据节点类型获取颜色配置
 */
function getNodeColors(nodeType: NodeType): {
  primary: string;
  background: string;
  border: string;
} {
  const definition = getNodeDefinition(nodeType);
  const color = definition?.color || '#1890ff';

  // 根据主色生成背景色和边框色
  const colorMap: Record<string, { background: string; border: string }> = {
    '#52c41a': { background: '#f6ffed', border: '#b7eb8f' }, // 绿色 - 数据源
    '#1890ff': { background: '#e6f7ff', border: '#91d5ff' }, // 蓝色 - 转换
    '#722ed1': { background: '#f9f0ff', border: '#d3adf7' }, // 紫色 - 联接/合并
    '#fa8c16': { background: '#fff7e6', border: '#ffd591' }, // 橙色 - 表达式/脚本
    '#eb2f96': { background: '#fff0f6', border: '#ffadd2' }, // 粉色 - 分支
    '#f5222d': { background: '#fff1f0', border: '#ffa39e' }, // 红色 - 目标
  };

  const colors = colorMap[color] || { background: '#f5f5f5', border: '#d9d9d9' };

  return {
    primary: color,
    background: colors.background,
    border: colors.border,
  };
}

/**
 * 将 ETL 图标名称映射到 Cloudscape Icon 名称
 */
function mapIconName(iconName: string): IconProps.Name {
  const iconMap: Record<string, IconProps.Name> = {
    database: 'folder',
    edit: 'edit',
    filter: 'filter',
    calculator: 'script',
    merge: 'share',
    cluster: 'group-active',
    'sort-ascending': 'arrow-left',
    copy: 'copy',
    search: 'search',
    function: 'script',
    code: 'file',
    branches: 'share',
    export: 'upload',
  };

  return iconMap[iconName] || 'status-info';
}

/**
 * 获取状态指示器类型
 */
function getStatusType(
  status?: ETLNodeType['status']
): 'success' | 'error' | 'warning' | 'info' | 'loading' | 'pending' {
  switch (status) {
    case 'running':
      return 'loading';
    case 'success':
      return 'success';
    case 'error':
      return 'error';
    case 'warning':
      return 'warning';
    case 'idle':
    default:
      return 'pending';
  }
}

/**
 * 获取状态文本
 */
function getStatusText(status?: ETLNodeType['status']): string {
  switch (status) {
    case 'running':
      return '运行中';
    case 'success':
      return '成功';
    case 'error':
      return '错误';
    case 'warning':
      return '警告';
    case 'idle':
    default:
      return '空闲';
  }
}

// ============================================================================
// 端口组件
// ============================================================================

interface PortProps {
  port: NodePort;
  type: 'input' | 'output';
  color: string;
  onClick?: () => void;
  onMouseEnter?: () => void;
  onMouseLeave?: () => void;
}

const Port: React.FC<PortProps> = ({
  port,
  type,
  color,
  onClick,
  onMouseEnter,
  onMouseLeave,
}) => {
  const isInput = type === 'input';

  return (
    <div
      onClick={(e) => {
        e.stopPropagation();
        onClick?.();
      }}
      onMouseEnter={onMouseEnter}
      onMouseLeave={onMouseLeave}
      title={port.name}
      style={{
        position: 'absolute',
        [isInput ? 'left' : 'right']: -6,
        width: 12,
        height: 12,
        borderRadius: '50%',
        backgroundColor: '#fff',
        border: `2px solid ${color}`,
        cursor: 'pointer',
        transition: 'transform 0.2s, box-shadow 0.2s',
        zIndex: 10,
      }}
      onMouseOver={(e) => {
        (e.currentTarget as HTMLDivElement).style.transform = 'scale(1.2)';
        (e.currentTarget as HTMLDivElement).style.boxShadow = `0 0 0 3px ${color}40`;
      }}
      onMouseOut={(e) => {
        (e.currentTarget as HTMLDivElement).style.transform = 'scale(1)';
        (e.currentTarget as HTMLDivElement).style.boxShadow = 'none';
      }}
    />
  );
};

// ============================================================================
// 端口容器组件
// ============================================================================

interface PortContainerProps {
  ports: NodePort[];
  type: 'input' | 'output';
  color: string;
  onPortClick?: (port: NodePort) => void;
  onPortMouseEnter?: (port: NodePort) => void;
  onPortMouseLeave?: (port: NodePort) => void;
}

const PortContainer: React.FC<PortContainerProps> = ({
  ports,
  type,
  color,
  onPortClick,
  onPortMouseEnter,
  onPortMouseLeave,
}) => {
  if (ports.length === 0) return null;

  const isInput = type === 'input';

  return (
    <div
      style={{
        position: 'absolute',
        [isInput ? 'left' : 'right']: 0,
        top: 0,
        bottom: 0,
        display: 'flex',
        flexDirection: 'column',
        justifyContent: 'center',
        gap: 8,
      }}
    >
      {ports.map((port) => (
        <Port
          key={port.id}
          port={port}
          type={type}
          color={color}
          onClick={() => onPortClick?.(port)}
          onMouseEnter={() => onPortMouseEnter?.(port)}
          onMouseLeave={() => onPortMouseLeave?.(port)}
        />
      ))}
    </div>
  );
};

// ============================================================================
// 主组件
// ============================================================================

export const ETLNode: React.FC<ETLNodeProps> = ({
  node,
  isSelected = false,
  isDragging = false,
  onClick,
  onDoubleClick,
  onPortClick,
  onPortMouseEnter,
  onPortMouseLeave,
}) => {
  // 获取节点定义和颜色
  const definition = useMemo(() => getNodeDefinition(node.type), [node.type]);
  const colors = useMemo(() => getNodeColors(node.type), [node.type]);

  // 计算节点样式
  const nodeStyle = useMemo(
    () => ({
      position: 'relative' as const,
      minWidth: 160,
      maxWidth: 220,
      padding: '12px 16px',
      backgroundColor: colors.background,
      border: `2px solid ${isSelected ? colors.primary : colors.border}`,
      borderRadius: 8,
      cursor: isDragging ? 'grabbing' : 'grab',
      boxShadow: isSelected
        ? `0 0 0 2px ${colors.primary}40, 0 4px 12px rgba(0, 0, 0, 0.15)`
        : isDragging
          ? '0 8px 24px rgba(0, 0, 0, 0.2)'
          : '0 2px 8px rgba(0, 0, 0, 0.08)',
      transform: isDragging ? 'scale(1.02)' : 'scale(1)',
      transition: 'transform 0.2s, box-shadow 0.2s, border-color 0.2s',
      userSelect: 'none' as const,
    }),
    [colors, isSelected, isDragging]
  );

  // 获取图标名称
  const iconName = useMemo(
    () => mapIconName(definition?.icon || 'status-info'),
    [definition]
  );

  // 处理点击事件
  const handleClick = (e: React.MouseEvent) => {
    e.stopPropagation();
    onClick?.(node);
  };

  // 处理双击事件
  const handleDoubleClick = (e: React.MouseEvent) => {
    e.stopPropagation();
    onDoubleClick?.(node);
  };

  return (
    <div
      style={nodeStyle}
      onClick={handleClick}
      onDoubleClick={handleDoubleClick}
      data-node-id={node.id}
      data-node-type={node.type}
    >
      {/* 输入端口 */}
      <PortContainer
        ports={node.inputPorts}
        type="input"
        color={colors.primary}
        onPortClick={(port) => onPortClick?.(node, port)}
        onPortMouseEnter={(port) => onPortMouseEnter?.(node, port)}
        onPortMouseLeave={(port) => onPortMouseLeave?.(node, port)}
      />

      {/* 节点内容 */}
      <SpaceBetween size="xs">
        {/* 标题行：图标 + 名称 */}
        <Box>
          <SpaceBetween direction="horizontal" size="xs">
            <div
              style={{
                width: 28,
                height: 28,
                borderRadius: 6,
                backgroundColor: colors.primary,
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
              }}
            >
              <Icon name={iconName} variant="inverted" />
            </div>
            <Box variant="strong" fontSize="body-s">
              {node.name}
            </Box>
          </SpaceBetween>
        </Box>

        {/* 节点描述（如果有） */}
        {node.description && (
          <Box
            variant="small"
            color="text-body-secondary"
            fontSize="body-s"
          >
            {node.description.length > 30
              ? `${node.description.substring(0, 30)}...`
              : node.description}
          </Box>
        )}

        {/* 状态行 */}
        <Box>
          <SpaceBetween direction="horizontal" size="xs">
            {/* 状态指示器 */}
            {node.status && (
              <StatusIndicator type={getStatusType(node.status)}>
                {getStatusText(node.status)}
              </StatusIndicator>
            )}

            {/* 类别标签 */}
            {definition && (
              <Badge
                color={
                  definition.category === 'source'
                    ? 'green'
                    : definition.category === 'output'
                      ? 'red'
                      : 'blue'
                }
              >
                {definition.category === 'source'
                  ? '数据源'
                  : definition.category === 'output'
                    ? '输出'
                    : '转换'}
              </Badge>
            )}
          </SpaceBetween>
        </Box>

        {/* 统计信息（如果有） */}
        {node.statistics && (
          <Box variant="small" color="text-body-secondary">
            <SpaceBetween direction="horizontal" size="xs">
              {node.statistics.inputRows !== undefined && (
                <span>输入: {formatNumber(node.statistics.inputRows)}</span>
              )}
              {node.statistics.outputRows !== undefined && (
                <span>输出: {formatNumber(node.statistics.outputRows)}</span>
              )}
            </SpaceBetween>
          </Box>
        )}

        {/* 错误信息（如果有） */}
        {node.errorMessage && (
          <Box variant="small" color="text-status-error">
            {node.errorMessage.length > 50
              ? `${node.errorMessage.substring(0, 50)}...`
              : node.errorMessage}
          </Box>
        )}
      </SpaceBetween>

      {/* 输出端口 */}
      <PortContainer
        ports={node.outputPorts}
        type="output"
        color={colors.primary}
        onPortClick={(port) => onPortClick?.(node, port)}
        onPortMouseEnter={(port) => onPortMouseEnter?.(node, port)}
        onPortMouseLeave={(port) => onPortMouseLeave?.(node, port)}
      />
    </div>
  );
};

// ============================================================================
// 辅助函数
// ============================================================================

/**
 * 格式化数字显示
 */
function formatNumber(num: number): string {
  if (num >= 1000000) {
    return `${(num / 1000000).toFixed(1)}M`;
  }
  if (num >= 1000) {
    return `${(num / 1000).toFixed(1)}K`;
  }
  return num.toString();
}

export default ETLNode;
