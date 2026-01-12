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
  findNextAvailablePosition,
  type GridConfig,
} from '../gridUtils';
import type { WidgetLayout } from '@/types';

describe('gridUtils', () => {
  const defaultGridConfig: GridConfig = {
    columns: 12,
    rowHeight: 50,
    gap: 16,
    containerWidth: 1200,
  };

  describe('calculateCanvasHeight', () => {
    it('没有 widget 时应该返回最小高度', () => {
      const height = calculateCanvasHeight([], defaultGridConfig);
      expect(height).toBeGreaterThan(0);
    });

    it('应该根据 widget 位置计算高度', () => {
      const widgets: WidgetLayout[] = [
        { id: '1', widgetId: 'w1', x: 0, y: 0, width: 4, height: 3, minWidth: 2, minHeight: 2 },
        { id: '2', widgetId: 'w2', x: 0, y: 5, width: 4, height: 4, minWidth: 2, minHeight: 2 },
      ];

      const height = calculateCanvasHeight(widgets, defaultGridConfig);

      // 最底部的 widget 是 y=5, height=4，所以总行数是 9
      // 高度 = 9 * rowHeight + padding
      expect(height).toBeGreaterThan(9 * defaultGridConfig.rowHeight);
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

      // 12 列 + 1 = 13 条垂直线
      expect(lines.vertical.length).toBe(defaultGridConfig.columns + 1);
    });
  });

  describe('snapToGrid', () => {
    it('应该将像素位置吸附到最近的网格', () => {
      const snapped = snapToGrid(125, 75, defaultGridConfig);

      // 应该返回网格单位
      expect(snapped.x).toBeGreaterThanOrEqual(0);
      expect(snapped.y).toBeGreaterThanOrEqual(0);
      expect(Number.isInteger(snapped.x)).toBe(true);
      expect(Number.isInteger(snapped.y)).toBe(true);
    });

    it('负值应该被限制为 0', () => {
      const snapped = snapToGrid(-100, -50, defaultGridConfig);

      expect(snapped.x).toBe(0);
      expect(snapped.y).toBe(0);
    });
  });

  describe('gridToPixel', () => {
    it('应该将网格坐标转换为像素坐标', () => {
      const pixel = gridToPixel(2, 3, defaultGridConfig);

      expect(pixel.x).toBeGreaterThan(0);
      expect(pixel.y).toBeGreaterThan(0);
    });

    it('原点应该转换为原点', () => {
      const pixel = gridToPixel(0, 0, defaultGridConfig);

      expect(pixel.x).toBe(0);
      expect(pixel.y).toBe(0);
    });
  });

  describe('pixelToGrid', () => {
    it('应该将像素坐标转换为网格坐标', () => {
      const grid = pixelToGrid(200, 150, defaultGridConfig);

      expect(Number.isInteger(grid.x)).toBe(true);
      expect(Number.isInteger(grid.y)).toBe(true);
    });

    it('gridToPixel 和 pixelToGrid 应该互逆', () => {
      const originalX = 3;
      const originalY = 4;

      const pixel = gridToPixel(originalX, originalY, defaultGridConfig);
      const grid = pixelToGrid(pixel.x, pixel.y, defaultGridConfig);

      expect(grid.x).toBe(originalX);
      expect(grid.y).toBe(originalY);
    });
  });

  describe('checkCollision', () => {
    const widgets: WidgetLayout[] = [
      { id: '1', widgetId: 'w1', x: 0, y: 0, width: 4, height: 3, minWidth: 2, minHeight: 2 },
      { id: '2', widgetId: 'w2', x: 6, y: 0, width: 4, height: 3, minWidth: 2, minHeight: 2 },
    ];

    it('不重叠时应该返回 false', () => {
      const newWidget = { x: 0, y: 5, width: 4, height: 3 };
      const collision = checkCollision(newWidget, widgets, defaultGridConfig);

      expect(collision).toBe(false);
    });

    it('重叠时应该返回 true', () => {
      const newWidget = { x: 1, y: 1, width: 4, height: 3 };
      const collision = checkCollision(newWidget, widgets, defaultGridConfig);

      expect(collision).toBe(true);
    });

    it('相邻但不重叠时应该返回 false', () => {
      const newWidget = { x: 4, y: 0, width: 2, height: 3 };
      const collision = checkCollision(newWidget, widgets, defaultGridConfig);

      expect(collision).toBe(false);
    });

    it('排除自身时不应该检测到碰撞', () => {
      const newWidget = { x: 0, y: 0, width: 4, height: 3 };
      const collision = checkCollision(newWidget, widgets, defaultGridConfig, '1');

      expect(collision).toBe(false);
    });
  });

  describe('findNextAvailablePosition', () => {
    it('空画布时应该返回原点', () => {
      const position = findNextAvailablePosition(4, 3, [], defaultGridConfig);

      expect(position.x).toBe(0);
      expect(position.y).toBe(0);
    });

    it('应该找到不重叠的位置', () => {
      const widgets: WidgetLayout[] = [
        { id: '1', widgetId: 'w1', x: 0, y: 0, width: 4, height: 3, minWidth: 2, minHeight: 2 },
      ];

      const position = findNextAvailablePosition(4, 3, widgets, defaultGridConfig);

      // 新位置不应该与现有 widget 重叠
      const collision = checkCollision(
        { x: position.x, y: position.y, width: 4, height: 3 },
        widgets,
        defaultGridConfig
      );

      expect(collision).toBe(false);
    });
  });
});
