/**
 * gridUtils 工具函数测试
 */

import { describe, it, expect } from 'vitest';
import {
  calculateCanvasHeight,
  generateGridLines,
  snapToGrid,
  gridToPixel,
  pixelToGrid,
  checkCollision,
  findAvailablePosition,
  clampToGrid,
  calculateNewPosition,
  calculateNewSize,
  getColumnWidth,
  DEFAULT_GRID_CONFIG,
  type GridConfig,
} from '../gridUtils';
import type { WidgetLayout } from '@/types';

describe('gridUtils', () => {
  const defaultGridConfig: GridConfig = {
    columns: 12,
    rowHeight: 50,
    margin: [10, 10],
    containerPadding: [10, 10],
    containerWidth: 1200,
  };

  // 创建测试用的 WidgetLayout
  const createWidget = (id: string, x: number, y: number, width: number, height: number): WidgetLayout => ({
    id,
    type: 'chart',
    widgetType: 'chart',
    position: { x, y },
    size: { width, height },
    config: { type: 'chart', datasetId: '', chartConfig: { type: 'bar', dimensions: [], measures: [] } },
  });

  describe('getColumnWidth', () => {
    it('应该正确计算列宽', () => {
      const width = getColumnWidth(defaultGridConfig);
      expect(width).toBeGreaterThan(0);
    });
  });

  describe('calculateCanvasHeight', () => {
    it('没有 widget 时应该返回最小高度', () => {
      const height = calculateCanvasHeight([], defaultGridConfig);
      expect(height).toBeGreaterThan(0);
    });

    it('应该根据 widget 位置计算高度', () => {
      const widgets: WidgetLayout[] = [
        createWidget('1', 0, 0, 4, 3),
        createWidget('2', 0, 5, 4, 4),
      ];

      const height = calculateCanvasHeight(widgets, defaultGridConfig);
      // 最底部的 widget 是 y=5, height=4，所以底部是 y=9
      expect(height).toBeGreaterThan(0);
    });
  });

  describe('generateGridLines', () => {
    it('应该生成垂直和水平网格线', () => {
      const lines = generateGridLines(defaultGridConfig, 600);

      expect(lines.vertical).toBeDefined();
      expect(lines.horizontal).toBeDefined();
      expect(lines.vertical.length).toBeGreaterThan(0);
      expect(lines.horizontal.length).toBeGreaterThan(0);
    });

    it('垂直线数量应该等于列数加 1', () => {
      const lines = generateGridLines(defaultGridConfig, 600);
      expect(lines.vertical.length).toBe(defaultGridConfig.columns + 1);
    });
  });

  describe('snapToGrid', () => {
    it('应该将像素位置吸附到最近的网格', () => {
      const snapped = snapToGrid(125, 75, defaultGridConfig);

      expect(snapped.x).toBeGreaterThanOrEqual(0);
      expect(snapped.y).toBeGreaterThanOrEqual(0);
      expect(Number.isInteger(snapped.x)).toBe(true);
      expect(Number.isInteger(snapped.y)).toBe(true);
    });
  });

  describe('gridToPixel', () => {
    it('应该将网格坐标转换为像素坐标', () => {
      const pixel = gridToPixel({ x: 2, y: 3 }, { width: 4, height: 3 }, defaultGridConfig);

      expect(pixel.x).toBeGreaterThan(0);
      expect(pixel.y).toBeGreaterThan(0);
      expect(pixel.width).toBeGreaterThan(0);
      expect(pixel.height).toBeGreaterThan(0);
    });

    it('原点应该在 padding 位置', () => {
      const pixel = gridToPixel({ x: 0, y: 0 }, { width: 1, height: 1 }, defaultGridConfig);

      expect(pixel.x).toBe(defaultGridConfig.containerPadding[0]);
      expect(pixel.y).toBe(defaultGridConfig.containerPadding[1]);
    });
  });

  describe('pixelToGrid', () => {
    it('应该将像素坐标转换为网格坐标', () => {
      const grid = pixelToGrid(200, 150, defaultGridConfig);

      expect(Number.isInteger(grid.x)).toBe(true);
      expect(Number.isInteger(grid.y)).toBe(true);
    });

    it('边界值应该被限制', () => {
      const grid = pixelToGrid(-100, -100, defaultGridConfig);

      expect(grid.x).toBe(0);
      expect(grid.y).toBe(0);
    });
  });

  describe('checkCollision', () => {
    const widgets: WidgetLayout[] = [
      createWidget('1', 0, 0, 4, 3),
      createWidget('2', 6, 0, 4, 3),
    ];

    it('不重叠时应该返回 false', () => {
      const newWidget = createWidget('3', 0, 5, 4, 3);
      const collision = checkCollision(newWidget, widgets);

      expect(collision).toBe(false);
    });

    it('重叠时应该返回 true', () => {
      const newWidget = createWidget('3', 1, 1, 4, 3);
      const collision = checkCollision(newWidget, widgets);

      expect(collision).toBe(true);
    });

    it('相邻但不重叠时应该返回 false', () => {
      const newWidget = createWidget('3', 4, 0, 2, 3);
      const collision = checkCollision(newWidget, widgets);

      expect(collision).toBe(false);
    });

    it('排除自身时不应该检测到碰撞', () => {
      const newWidget = createWidget('1', 0, 0, 4, 3);
      const collision = checkCollision(newWidget, widgets, '1');

      expect(collision).toBe(false);
    });
  });

  describe('findAvailablePosition', () => {
    it('空画布时应该返回原点', () => {
      const position = findAvailablePosition({ width: 4, height: 3 }, [], defaultGridConfig);

      expect(position.x).toBe(0);
      expect(position.y).toBe(0);
    });

    it('应该找到不重叠的位置', () => {
      const widgets: WidgetLayout[] = [
        createWidget('1', 0, 0, 4, 3),
      ];

      const position = findAvailablePosition({ width: 4, height: 3 }, widgets, defaultGridConfig);
      const newWidget = createWidget('test', position.x, position.y, 4, 3);
      const collision = checkCollision(newWidget, widgets);

      expect(collision).toBe(false);
    });

    it('使用首选位置（如果可用）', () => {
      const position = findAvailablePosition(
        { width: 4, height: 3 },
        [],
        defaultGridConfig,
        { x: 2, y: 2 }
      );

      expect(position.x).toBe(2);
      expect(position.y).toBe(2);
    });
  });

  describe('clampToGrid', () => {
    it('应该将位置限制在网格边界内', () => {
      const position = clampToGrid({ x: 20, y: 5 }, { width: 4, height: 3 }, defaultGridConfig);

      expect(position.x).toBeLessThanOrEqual(defaultGridConfig.columns - 4);
      expect(position.y).toBeGreaterThanOrEqual(0);
    });

    it('负值应该被限制为 0', () => {
      const position = clampToGrid({ x: -5, y: -3 }, { width: 4, height: 3 }, defaultGridConfig);

      expect(position.x).toBe(0);
      expect(position.y).toBe(0);
    });
  });

  describe('calculateNewPosition', () => {
    it('应该根据拖拽偏移计算新位置', () => {
      const newPos = calculateNewPosition({ x: 2, y: 3 }, 100, 50, defaultGridConfig);

      expect(newPos.x).toBeGreaterThanOrEqual(0);
      expect(newPos.y).toBeGreaterThanOrEqual(0);
    });

    it('负偏移应该减少位置', () => {
      const newPos = calculateNewPosition({ x: 5, y: 5 }, -500, -500, defaultGridConfig);

      expect(newPos.x).toBe(0);
      expect(newPos.y).toBe(0);
    });
  });

  describe('calculateNewSize', () => {
    it('应该根据调整偏移计算新尺寸', () => {
      const newSize = calculateNewSize({ width: 4, height: 3 }, 100, 50, defaultGridConfig);

      expect(newSize.width).toBeGreaterThanOrEqual(2);
      expect(newSize.height).toBeGreaterThanOrEqual(2);
    });

    it('不应该小于最小尺寸', () => {
      const newSize = calculateNewSize({ width: 4, height: 3 }, -1000, -1000, defaultGridConfig);

      expect(newSize.width).toBe(2); // 默认最小宽度
      expect(newSize.height).toBe(2); // 默认最小高度
    });

    it('应该遵守自定义最小尺寸', () => {
      const newSize = calculateNewSize(
        { width: 4, height: 3 },
        -1000,
        -1000,
        defaultGridConfig,
        { width: 3, height: 4 }
      );

      expect(newSize.width).toBe(3);
      expect(newSize.height).toBe(4);
    });
  });

  describe('DEFAULT_GRID_CONFIG', () => {
    it('应该有合理的默认值', () => {
      expect(DEFAULT_GRID_CONFIG.columns).toBe(24);
      expect(DEFAULT_GRID_CONFIG.rowHeight).toBe(30);
      expect(DEFAULT_GRID_CONFIG.margin).toEqual([10, 10]);
      expect(DEFAULT_GRID_CONFIG.containerPadding).toEqual([10, 10]);
    });
  });
});
