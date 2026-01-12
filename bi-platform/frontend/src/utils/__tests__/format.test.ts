/**
 * format 工具函数测试
 */

import { describe, it, expect } from 'vitest';
import {
  formatDate,
  formatDateTime,
  formatRelativeTime,
  formatNumber,
  formatPercent,
  formatCurrency,
  formatBytes,
  formatDuration,
  truncateText,
} from '../format';

describe('format utils', () => {
  describe('formatDate', () => {
    it('应该格式化日期为 YYYY-MM-DD', () => {
      const date = new Date('2024-03-15T10:30:00Z');
      expect(formatDate(date)).toMatch(/2024-03-15/);
    });

    it('应该处理字符串日期', () => {
      expect(formatDate('2024-03-15')).toMatch(/2024-03-15/);
    });

    it('无效日期应该返回空字符串', () => {
      expect(formatDate('invalid')).toBe('');
    });

    it('null/undefined 应该返回空字符串', () => {
      expect(formatDate(null as unknown as Date)).toBe('');
      expect(formatDate(undefined as unknown as Date)).toBe('');
    });
  });

  describe('formatDateTime', () => {
    it('应该格式化日期时间', () => {
      const date = new Date('2024-03-15T10:30:00Z');
      const result = formatDateTime(date);
      expect(result).toContain('2024');
      expect(result).toContain('03');
      expect(result).toContain('15');
    });

    it('应该包含时间部分', () => {
      const date = new Date('2024-03-15T14:30:00');
      const result = formatDateTime(date);
      expect(result).toMatch(/\d{2}:\d{2}/);
    });
  });

  describe('formatRelativeTime', () => {
    it('刚刚应该返回 "刚刚"', () => {
      const now = new Date();
      expect(formatRelativeTime(now)).toBe('刚刚');
    });

    it('几分钟前', () => {
      const fiveMinutesAgo = new Date(Date.now() - 5 * 60 * 1000);
      expect(formatRelativeTime(fiveMinutesAgo)).toContain('分钟前');
    });

    it('几小时前', () => {
      const twoHoursAgo = new Date(Date.now() - 2 * 60 * 60 * 1000);
      expect(formatRelativeTime(twoHoursAgo)).toContain('小时前');
    });

    it('几天前', () => {
      const threeDaysAgo = new Date(Date.now() - 3 * 24 * 60 * 60 * 1000);
      expect(formatRelativeTime(threeDaysAgo)).toContain('天前');
    });
  });

  describe('formatNumber', () => {
    it('应该格式化整数', () => {
      expect(formatNumber(1234567)).toBe('1,234,567');
    });

    it('应该格式化小数', () => {
      expect(formatNumber(1234.56, 2)).toBe('1,234.56');
    });

    it('应该处理负数', () => {
      expect(formatNumber(-1234.56, 2)).toBe('-1,234.56');
    });

    it('应该处理 0', () => {
      expect(formatNumber(0)).toBe('0');
    });

    it('应该处理大数', () => {
      expect(formatNumber(1e12)).toContain('1,000,000,000,000');
    });
  });

  describe('formatPercent', () => {
    it('应该格式化百分比', () => {
      expect(formatPercent(0.5)).toBe('50%');
    });

    it('应该处理小数位数', () => {
      expect(formatPercent(0.1234, 2)).toBe('12.34%');
    });

    it('应该处理 0', () => {
      expect(formatPercent(0)).toBe('0%');
    });

    it('应该处理超过 100%', () => {
      expect(formatPercent(1.5)).toBe('150%');
    });

    it('应该处理负数', () => {
      expect(formatPercent(-0.25)).toBe('-25%');
    });
  });

  describe('formatCurrency', () => {
    it('应该格式化货币 (CNY)', () => {
      const result = formatCurrency(1234.56, 'CNY');
      expect(result).toContain('1,234.56');
      expect(result).toMatch(/¥|CNY/);
    });

    it('应该格式化货币 (USD)', () => {
      const result = formatCurrency(1234.56, 'USD');
      expect(result).toContain('1,234.56');
      expect(result).toMatch(/\$|USD/);
    });

    it('应该处理 0', () => {
      const result = formatCurrency(0, 'CNY');
      expect(result).toContain('0');
    });

    it('应该处理负数', () => {
      const result = formatCurrency(-1234.56, 'CNY');
      expect(result).toContain('1,234.56');
      expect(result).toContain('-');
    });
  });

  describe('formatBytes', () => {
    it('应该格式化字节', () => {
      expect(formatBytes(0)).toBe('0 Bytes');
      expect(formatBytes(1023)).toBe('1023 Bytes');
    });

    it('应该格式化 KB', () => {
      expect(formatBytes(1024)).toBe('1 KB');
      expect(formatBytes(1536)).toBe('1.5 KB');
    });

    it('应该格式化 MB', () => {
      expect(formatBytes(1024 * 1024)).toBe('1 MB');
    });

    it('应该格式化 GB', () => {
      expect(formatBytes(1024 * 1024 * 1024)).toBe('1 GB');
    });

    it('应该格式化 TB', () => {
      expect(formatBytes(1024 * 1024 * 1024 * 1024)).toBe('1 TB');
    });
  });

  describe('formatDuration', () => {
    it('应该格式化秒', () => {
      expect(formatDuration(45)).toBe('45 秒');
    });

    it('应该格式化分钟和秒', () => {
      expect(formatDuration(125)).toBe('2 分 5 秒');
    });

    it('应该格式化小时', () => {
      expect(formatDuration(3665)).toBe('1 小时 1 分 5 秒');
    });

    it('应该处理 0', () => {
      expect(formatDuration(0)).toBe('0 秒');
    });
  });

  describe('truncateText', () => {
    it('短文本不应该被截断', () => {
      expect(truncateText('Hello', 10)).toBe('Hello');
    });

    it('长文本应该被截断', () => {
      expect(truncateText('Hello World This Is Long', 10)).toBe('Hello W...');
    });

    it('应该支持自定义省略号', () => {
      expect(truncateText('Hello World', 8, '…')).toBe('Hello W…');
    });

    it('应该处理空字符串', () => {
      expect(truncateText('', 10)).toBe('');
    });

    it('应该处理 undefined/null', () => {
      expect(truncateText(undefined as unknown as string, 10)).toBe('');
      expect(truncateText(null as unknown as string, 10)).toBe('');
    });
  });
});
