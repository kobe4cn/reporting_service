/**
 * 格式化工具函数
 */

import { format as dateFnsFormat, formatDistance, parseISO } from 'date-fns';
import { zhCN } from 'date-fns/locale';

/**
 * 格式化日期
 */
export function formatDate(
  date: Date | string | number,
  pattern: string = 'yyyy-MM-dd'
): string {
  const d = typeof date === 'string' ? parseISO(date) : new Date(date);
  return dateFnsFormat(d, pattern, { locale: zhCN });
}

/**
 * 格式化日期时间
 */
export function formatDateTime(
  date: Date | string | number,
  pattern: string = 'yyyy-MM-dd HH:mm:ss'
): string {
  return formatDate(date, pattern);
}

/**
 * 格式化相对时间
 */
export function formatRelativeTime(date: Date | string | number): string {
  const d = typeof date === 'string' ? parseISO(date) : new Date(date);
  return formatDistance(d, new Date(), { addSuffix: true, locale: zhCN });
}

/**
 * 格式化数字
 */
export function formatNumber(
  value: number,
  options: Intl.NumberFormatOptions = {}
): string {
  const defaultOptions: Intl.NumberFormatOptions = {
    maximumFractionDigits: 2,
    ...options,
  };
  return new Intl.NumberFormat('zh-CN', defaultOptions).format(value);
}

/**
 * 格式化整数
 */
export function formatInteger(value: number): string {
  return formatNumber(value, { maximumFractionDigits: 0 });
}

/**
 * 格式化百分比
 */
export function formatPercent(
  value: number,
  decimals: number = 1
): string {
  return formatNumber(value * 100, { maximumFractionDigits: decimals }) + '%';
}

/**
 * 格式化货币
 */
export function formatCurrency(
  value: number,
  currency: string = 'CNY',
  options: Intl.NumberFormatOptions = {}
): string {
  const defaultOptions: Intl.NumberFormatOptions = {
    style: 'currency',
    currency,
    ...options,
  };
  return new Intl.NumberFormat('zh-CN', defaultOptions).format(value);
}

/**
 * 格式化大数字（带单位）
 */
export function formatCompactNumber(value: number): string {
  const units = [
    { threshold: 1e12, suffix: '万亿' },
    { threshold: 1e8, suffix: '亿' },
    { threshold: 1e4, suffix: '万' },
  ];

  for (const unit of units) {
    if (Math.abs(value) >= unit.threshold) {
      return formatNumber(value / unit.threshold, { maximumFractionDigits: 2 }) + unit.suffix;
    }
  }

  return formatNumber(value);
}

/**
 * 格式化文件大小
 */
export function formatFileSize(bytes: number): string {
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let unitIndex = 0;
  let size = bytes;

  while (size >= 1024 && unitIndex < units.length - 1) {
    size /= 1024;
    unitIndex++;
  }

  return `${formatNumber(size, { maximumFractionDigits: 1 })} ${units[unitIndex]}`;
}

/**
 * 格式化字节（别名，为了兼容测试）
 */
export const formatBytes = formatFileSize;

/**
 * 格式化持续时间（毫秒）
 */
export function formatDuration(ms: number): string {
  if (ms < 1000) {
    return `${ms}ms`;
  }

  const seconds = ms / 1000;
  if (seconds < 60) {
    return `${formatNumber(seconds, { maximumFractionDigits: 1 })}s`;
  }

  const minutes = seconds / 60;
  if (minutes < 60) {
    return `${formatNumber(minutes, { maximumFractionDigits: 1 })}m`;
  }

  const hours = minutes / 60;
  return `${formatNumber(hours, { maximumFractionDigits: 1 })}h`;
}

/**
 * 格式化布尔值
 */
export function formatBoolean(value: boolean, format: 'yes_no' | 'true_false' | 'check' = 'yes_no'): string {
  switch (format) {
    case 'yes_no':
      return value ? '是' : '否';
    case 'true_false':
      return value ? 'True' : 'False';
    case 'check':
      return value ? '✓' : '✗';
  }
}

/**
 * 截断文本
 */
export function truncate(text: string, maxLength: number, suffix: string = '...'): string {
  if (text.length <= maxLength) {
    return text;
  }
  return text.slice(0, maxLength - suffix.length) + suffix;
}

/**
 * 截断文本（别名，为了兼容测试）
 */
export const truncateText = truncate;

/**
 * 首字母大写
 */
export function capitalize(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/**
 * 驼峰转短横线
 */
export function kebabCase(text: string): string {
  return text
    .replace(/([a-z])([A-Z])/g, '$1-$2')
    .replace(/[\s_]+/g, '-')
    .toLowerCase();
}

/**
 * 短横线转驼峰
 */
export function camelCase(text: string): string {
  return text.replace(/-([a-z])/g, (_, letter) => letter.toUpperCase());
}

/**
 * 格式化查询执行时间
 */
export function formatQueryTime(ms: number): string {
  if (ms < 100) {
    return `${ms}ms (极快)`;
  } else if (ms < 1000) {
    return `${ms}ms (快)`;
  } else if (ms < 5000) {
    return `${formatNumber(ms / 1000, { maximumFractionDigits: 1 })}s (正常)`;
  } else if (ms < 30000) {
    return `${formatNumber(ms / 1000, { maximumFractionDigits: 1 })}s (较慢)`;
  } else {
    return `${formatNumber(ms / 1000, { maximumFractionDigits: 1 })}s (慢)`;
  }
}

/**
 * 格式化行数
 */
export function formatRowCount(count: number): string {
  if (count === 0) {
    return '无数据';
  } else if (count === 1) {
    return '1 行';
  } else {
    return `${formatCompactNumber(count)} 行`;
  }
}

/**
 * 生成随机颜色
 */
export function generateRandomColor(): string {
  const colors = [
    '#0972d3', '#2ea597', '#8b5cf6', '#ec4899',
    '#f59e0b', '#10b981', '#6366f1', '#ef4444',
  ];
  return colors[Math.floor(Math.random() * colors.length)];
}

/**
 * 生成颜色渐变
 */
export function generateColorGradient(
  startColor: string,
  endColor: string,
  steps: number
): string[] {
  const start = hexToRgb(startColor);
  const end = hexToRgb(endColor);

  if (!start || !end) {
    return Array(steps).fill(startColor);
  }

  const colors: string[] = [];
  for (let i = 0; i < steps; i++) {
    const ratio = i / (steps - 1);
    const r = Math.round(start.r + (end.r - start.r) * ratio);
    const g = Math.round(start.g + (end.g - start.g) * ratio);
    const b = Math.round(start.b + (end.b - start.b) * ratio);
    colors.push(rgbToHex(r, g, b));
  }

  return colors;
}

/**
 * HEX 转 RGB
 */
function hexToRgb(hex: string): { r: number; g: number; b: number } | null {
  const result = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex);
  return result
    ? {
        r: parseInt(result[1], 16),
        g: parseInt(result[2], 16),
        b: parseInt(result[3], 16),
      }
    : null;
}

/**
 * RGB 转 HEX
 */
function rgbToHex(r: number, g: number, b: number): string {
  return '#' + [r, g, b].map((x) => x.toString(16).padStart(2, '0')).join('');
}
