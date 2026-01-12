/**
 * 网格布局工具函数
 */

import type { Position, Size } from '@/types';
import type { WidgetLayout } from '@/types';

// 网格配置
export interface GridConfig {
  columns: number;
  rowHeight: number;
  margin: [number, number];
  containerPadding: [number, number];
  containerWidth: number;
  gap?: number;
}

// 默认网格配置
export const DEFAULT_GRID_CONFIG: GridConfig = {
  columns: 24,
  rowHeight: 30,
  margin: [10, 10],
  containerPadding: [10, 10],
  containerWidth: 1200,
};

/**
 * 计算单个网格单元的像素宽度
 */
export function getColumnWidth(config: GridConfig): number {
  const { columns, margin, containerPadding, containerWidth } = config;
  const totalMarginWidth = margin[0] * (columns - 1);
  const totalPaddingWidth = containerPadding[0] * 2;
  return (containerWidth - totalMarginWidth - totalPaddingWidth) / columns;
}

/**
 * 网格位置转换为像素位置
 */
export function gridToPixel(
  gridPosition: Position,
  gridSize: Size,
  config: GridConfig
): { x: number; y: number; width: number; height: number } {
  const columnWidth = getColumnWidth(config);
  const { rowHeight, margin, containerPadding } = config;

  const x =
    containerPadding[0] + gridPosition.x * (columnWidth + margin[0]);
  const y =
    containerPadding[1] + gridPosition.y * (rowHeight + margin[1]);
  const width =
    gridSize.width * columnWidth + (gridSize.width - 1) * margin[0];
  const height =
    gridSize.height * rowHeight + (gridSize.height - 1) * margin[1];

  return { x, y, width, height };
}

/**
 * 像素位置转换为网格位置
 */
export function pixelToGrid(
  pixelX: number,
  pixelY: number,
  config: GridConfig
): Position {
  const columnWidth = getColumnWidth(config);
  const { rowHeight, margin, containerPadding, columns } = config;

  const cellWidth = columnWidth + margin[0];
  const cellHeight = rowHeight + margin[1];

  let x = Math.round((pixelX - containerPadding[0]) / cellWidth);
  let y = Math.round((pixelY - containerPadding[1]) / cellHeight);

  // 边界检查
  x = Math.max(0, Math.min(x, columns - 1));
  y = Math.max(0, y);

  return { x, y };
}

/**
 * 计算 Widget 是否与其他 Widget 重叠
 */
export function checkCollision(
  widget: WidgetLayout,
  otherWidgets: WidgetLayout[],
  excludeId?: string
): boolean {
  for (const other of otherWidgets) {
    if (other.id === excludeId || other.id === widget.id) continue;

    const isColliding =
      widget.position.x < other.position.x + other.size.width &&
      widget.position.x + widget.size.width > other.position.x &&
      widget.position.y < other.position.y + other.size.height &&
      widget.position.y + widget.size.height > other.position.y;

    if (isColliding) return true;
  }

  return false;
}

/**
 * 查找可用位置 (避免重叠)
 */
export function findAvailablePosition(
  size: Size,
  existingWidgets: WidgetLayout[],
  config: GridConfig,
  preferredPosition?: Position
): Position {
  const { columns } = config;

  // 如果有首选位置且不冲突，直接使用
  if (preferredPosition) {
    const testWidget: WidgetLayout = {
      id: 'test',
      type: 'chart',
      widgetType: 'chart',
      position: preferredPosition,
      size,
      config: { type: 'chart', datasetId: '', chartConfig: { type: 'bar', dimensions: [], measures: [] } },
    };

    if (
      preferredPosition.x + size.width <= columns &&
      !checkCollision(testWidget, existingWidgets)
    ) {
      return preferredPosition;
    }
  }

  // 逐行扫描查找可用位置
  for (let y = 0; y < 1000; y++) {
    for (let x = 0; x <= columns - size.width; x++) {
      const position: Position = { x, y };
      const testWidget: WidgetLayout = {
        id: 'test',
        type: 'chart',
        widgetType: 'chart',
        position,
        size,
        config: { type: 'chart', datasetId: '', chartConfig: { type: 'bar', dimensions: [], measures: [] } },
      };

      if (!checkCollision(testWidget, existingWidgets)) {
        return position;
      }
    }
  }

  // 如果找不到位置，返回默认位置 (会重叠)
  return { x: 0, y: 0 };
}

/**
 * 确保 Widget 在网格边界内
 */
export function clampToGrid(
  position: Position,
  size: Size,
  config: GridConfig
): Position {
  const { columns } = config;

  return {
    x: Math.max(0, Math.min(position.x, columns - size.width)),
    y: Math.max(0, position.y),
  };
}

/**
 * 计算画布高度 (基于最底部的 Widget)
 */
export function calculateCanvasHeight(
  widgets: WidgetLayout[],
  config: GridConfig,
  minRows = 20
): number {
  const { rowHeight, margin, containerPadding } = config;

  let maxBottom = minRows;

  for (const widget of widgets) {
    const bottom = widget.position.y + widget.size.height;
    if (bottom > maxBottom) {
      maxBottom = bottom;
    }
  }

  // 添加额外空间
  maxBottom += 2;

  return maxBottom * rowHeight + (maxBottom - 1) * margin[1] + containerPadding[1] * 2;
}

/**
 * 生成网格线 (用于显示辅助线)
 */
export function generateGridLines(
  config: GridConfig,
  height: number
): { vertical: number[]; horizontal: number[] } {
  const columnWidth = getColumnWidth(config);
  const { columns, rowHeight, margin, containerPadding } = config;

  const vertical: number[] = [];
  const horizontal: number[] = [];

  // 垂直线
  for (let i = 0; i <= columns; i++) {
    vertical.push(containerPadding[0] + i * (columnWidth + margin[0]) - margin[0] / 2);
  }

  // 水平线
  const rows = Math.ceil(height / (rowHeight + margin[1]));
  for (let i = 0; i <= rows; i++) {
    horizontal.push(containerPadding[1] + i * (rowHeight + margin[1]) - margin[1] / 2);
  }

  return { vertical, horizontal };
}

/**
 * 对齐到网格
 */
export function snapToGrid(
  pixelX: number,
  pixelY: number,
  config: GridConfig
): Position {
  return pixelToGrid(pixelX, pixelY, config);
}

/**
 * 计算 Widget 的新位置 (拖拽时)
 */
export function calculateNewPosition(
  startPosition: Position,
  deltaX: number,
  deltaY: number,
  config: GridConfig
): Position {
  const columnWidth = getColumnWidth(config);
  const { rowHeight, margin } = config;

  const cellWidth = columnWidth + margin[0];
  const cellHeight = rowHeight + margin[1];

  const gridDeltaX = Math.round(deltaX / cellWidth);
  const gridDeltaY = Math.round(deltaY / cellHeight);

  return {
    x: Math.max(0, startPosition.x + gridDeltaX),
    y: Math.max(0, startPosition.y + gridDeltaY),
  };
}

/**
 * 计算 Widget 的新尺寸 (调整大小时)
 */
export function calculateNewSize(
  startSize: Size,
  deltaWidth: number,
  deltaHeight: number,
  config: GridConfig,
  minSize: Size = { width: 2, height: 2 }
): Size {
  const columnWidth = getColumnWidth(config);
  const { rowHeight, margin } = config;

  const cellWidth = columnWidth + margin[0];
  const cellHeight = rowHeight + margin[1];

  const gridDeltaWidth = Math.round(deltaWidth / cellWidth);
  const gridDeltaHeight = Math.round(deltaHeight / cellHeight);

  return {
    width: Math.max(minSize.width, startSize.width + gridDeltaWidth),
    height: Math.max(minSize.height, startSize.height + gridDeltaHeight),
  };
}
