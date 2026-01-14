/**
 * ThemeProvider 测试
 * 测试 SDK 的主题解析和生成功能
 */

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import {
  resolveTheme,
  generateCSSVariables,
  detectSystemDarkMode,
  toDashboardTheme,
} from '../core/ThemeProvider';
import type { EmbedThemeConfig } from '../types';

// Mock matchMedia
const mockMatchMedia = (matches: boolean) => {
  window.matchMedia = vi.fn().mockImplementation((query: string) => ({
    matches: query === '(prefers-color-scheme: dark)' ? matches : false,
    media: query,
    onchange: null,
    addListener: vi.fn(),
    removeListener: vi.fn(),
    addEventListener: vi.fn(),
    removeEventListener: vi.fn(),
    dispatchEvent: vi.fn(),
  }));
};

describe('resolveTheme', () => {
  beforeEach(() => {
    mockMatchMedia(false);
  });

  describe('mode resolution', () => {
    it('defaults to light mode', () => {
      const theme = resolveTheme();

      expect(theme.mode).toBe('light');
    });

    it('uses light mode when specified', () => {
      const theme = resolveTheme({ mode: 'light' });

      expect(theme.mode).toBe('light');
    });

    it('uses dark mode when specified', () => {
      const theme = resolveTheme({ mode: 'dark' });

      expect(theme.mode).toBe('dark');
    });

    it('detects system preference when auto', () => {
      mockMatchMedia(true); // 模拟系统偏好暗色模式

      const theme = resolveTheme({ mode: 'auto' });

      expect(theme.mode).toBe('dark');
    });

    it('detects system light preference when auto', () => {
      mockMatchMedia(false); // 模拟系统偏好亮色模式

      const theme = resolveTheme({ mode: 'auto' });

      expect(theme.mode).toBe('light');
    });
  });

  describe('color resolution', () => {
    it('provides default colors for light mode', () => {
      const theme = resolveTheme({ mode: 'light' });

      expect(theme.colors).toBeDefined();
      expect(theme.colors.primary).toBeDefined();
      expect(theme.colors.background).toBeDefined();
      expect(theme.colors.text).toBeDefined();
    });

    it('provides different colors for dark mode', () => {
      const lightTheme = resolveTheme({ mode: 'light' });
      const darkTheme = resolveTheme({ mode: 'dark' });

      expect(lightTheme.colors.background).not.toBe(darkTheme.colors.background);
      expect(lightTheme.colors.text).not.toBe(darkTheme.colors.text);
    });

    it('applies custom primary color', () => {
      const theme = resolveTheme({
        mode: 'light',
        primaryColor: '#ff0000',
      });

      expect(theme.colors.primary).toBe('#ff0000');
    });

    it('applies custom background color', () => {
      const theme = resolveTheme({
        mode: 'light',
        backgroundColor: '#f0f0f0',
      });

      expect(theme.colors.background).toBe('#f0f0f0');
    });

    it('applies custom text color', () => {
      const theme = resolveTheme({
        mode: 'light',
        textColor: '#333333',
      });

      expect(theme.colors.text).toBe('#333333');
    });

    it('applies custom chart palette', () => {
      const customPalette = ['#ff0000', '#00ff00', '#0000ff'];
      const theme = resolveTheme({
        mode: 'light',
        chartPalette: customPalette,
      });

      expect(theme.colors.chartPalette).toEqual(customPalette);
    });

    it('includes status colors', () => {
      const theme = resolveTheme();

      expect(theme.colors.success).toBeDefined();
      expect(theme.colors.warning).toBeDefined();
      expect(theme.colors.error).toBeDefined();
      expect(theme.colors.info).toBeDefined();
    });
  });

  describe('typography resolution', () => {
    it('provides default typography', () => {
      const theme = resolveTheme();

      expect(theme.typography).toBeDefined();
      expect(theme.typography.fontFamily).toBeDefined();
      expect(theme.typography.fontSize).toBeDefined();
      expect(theme.typography.fontWeight).toBeDefined();
    });

    it('applies custom font family', () => {
      const theme = resolveTheme({
        fontFamily: 'Arial, sans-serif',
      });

      expect(theme.typography.fontFamily).toBe('Arial, sans-serif');
    });

    it('applies custom font sizes', () => {
      const theme = resolveTheme({
        fontSize: {
          small: 10,
          medium: 12,
          large: 16,
          xlarge: 24,
        },
      });

      expect(theme.typography.fontSize.small).toBe(10);
      expect(theme.typography.fontSize.medium).toBe(12);
      expect(theme.typography.fontSize.large).toBe(16);
      expect(theme.typography.fontSize.xlarge).toBe(24);
    });

    it('uses default for missing font sizes', () => {
      const theme = resolveTheme({
        fontSize: {
          small: 10,
        } as any,
      });

      expect(theme.typography.fontSize.small).toBe(10);
      expect(theme.typography.fontSize.medium).toBeDefined();
    });
  });

  describe('border radius resolution', () => {
    it('provides default border radius', () => {
      const theme = resolveTheme();

      expect(theme.borderRadius).toBeDefined();
      expect(theme.borderRadius.small).toBeDefined();
      expect(theme.borderRadius.medium).toBeDefined();
      expect(theme.borderRadius.large).toBeDefined();
    });

    it('applies custom border radius', () => {
      const theme = resolveTheme({
        borderRadius: {
          small: 2,
          medium: 4,
          large: 8,
        },
      });

      expect(theme.borderRadius.small).toBe(2);
      expect(theme.borderRadius.medium).toBe(4);
      expect(theme.borderRadius.large).toBe(8);
    });
  });

  describe('custom CSS', () => {
    it('includes custom CSS when provided', () => {
      const customCss = '.custom { color: red; }';
      const theme = resolveTheme({
        customCss,
      });

      expect(theme.customCss).toBe(customCss);
    });

    it('omits custom CSS when not provided', () => {
      const theme = resolveTheme();

      expect(theme.customCss).toBeUndefined();
    });
  });
});

describe('generateCSSVariables', () => {
  it('generates color CSS variables', () => {
    const theme = resolveTheme({ mode: 'light' });
    const css = generateCSSVariables(theme);

    expect(css).toContain('--if-color-primary');
    expect(css).toContain('--if-color-background');
    expect(css).toContain('--if-color-text');
  });

  it('generates typography CSS variables', () => {
    const theme = resolveTheme();
    const css = generateCSSVariables(theme);

    expect(css).toContain('--if-font-family');
    expect(css).toContain('--if-font-size-small');
    expect(css).toContain('--if-font-size-medium');
    expect(css).toContain('--if-font-size-large');
  });

  it('generates border radius CSS variables', () => {
    const theme = resolveTheme();
    const css = generateCSSVariables(theme);

    expect(css).toContain('--if-border-radius-small');
    expect(css).toContain('--if-border-radius-medium');
    expect(css).toContain('--if-border-radius-large');
  });

  it('reflects custom colors in CSS variables', () => {
    const theme = resolveTheme({
      primaryColor: '#ff0000',
    });
    const css = generateCSSVariables(theme);

    expect(css).toContain('#ff0000');
  });

  it('reflects dark mode colors', () => {
    const lightTheme = resolveTheme({ mode: 'light' });
    const darkTheme = resolveTheme({ mode: 'dark' });

    const lightCss = generateCSSVariables(lightTheme);
    const darkCss = generateCSSVariables(darkTheme);

    // 背景色应该不同
    expect(lightCss).not.toBe(darkCss);
  });
});

describe('detectSystemDarkMode', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('returns false when matchMedia not available', () => {
    const originalWindow = global.window;
    // @ts-ignore
    delete global.window;

    const result = detectSystemDarkMode();

    global.window = originalWindow;
    expect(result).toBe(false);
  });

  it('returns true when system prefers dark mode', () => {
    mockMatchMedia(true);

    const result = detectSystemDarkMode();

    expect(result).toBe(true);
  });

  it('returns false when system prefers light mode', () => {
    mockMatchMedia(false);

    const result = detectSystemDarkMode();

    expect(result).toBe(false);
  });
});

describe('toDashboardTheme', () => {
  it('converts resolved theme to dashboard theme format', () => {
    const resolved = resolveTheme({ mode: 'light' });
    const dashboardTheme = toDashboardTheme(resolved);

    expect(dashboardTheme.name).toBeDefined();
    expect(dashboardTheme.colors).toBe(resolved.colors);
    expect(dashboardTheme.typography).toBe(resolved.typography);
  });

  it('names dark theme correctly', () => {
    const resolved = resolveTheme({ mode: 'dark' });
    const dashboardTheme = toDashboardTheme(resolved);

    expect(dashboardTheme.name).toContain('Dark');
  });

  it('names light theme correctly', () => {
    const resolved = resolveTheme({ mode: 'light' });
    const dashboardTheme = toDashboardTheme(resolved);

    expect(dashboardTheme.name).toContain('Light');
  });

  it('includes custom CSS', () => {
    const resolved = resolveTheme({ customCss: '.custom {}' });
    const dashboardTheme = toDashboardTheme(resolved);

    expect(dashboardTheme.customCss).toBe('.custom {}');
  });
});

describe('Theme Integration', () => {
  it('full theme customization workflow', () => {
    const config: EmbedThemeConfig = {
      mode: 'light',
      primaryColor: '#1890ff',
      backgroundColor: '#fafafa',
      textColor: '#262626',
      borderColor: '#d9d9d9',
      fontFamily: 'Inter, sans-serif',
      fontSize: {
        small: 11,
        medium: 13,
        large: 15,
        xlarge: 18,
      },
      borderRadius: {
        small: 2,
        medium: 4,
        large: 6,
      },
      chartPalette: ['#1890ff', '#52c41a', '#faad14', '#f5222d'],
      customCss: '.insightflow-embed { box-shadow: 0 2px 8px rgba(0,0,0,0.1); }',
    };

    const theme = resolveTheme(config);
    const css = generateCSSVariables(theme);
    const dashboardTheme = toDashboardTheme(theme);

    // 验证主题解析
    expect(theme.mode).toBe('light');
    expect(theme.colors.primary).toBe('#1890ff');
    expect(theme.colors.background).toBe('#fafafa');
    expect(theme.typography.fontFamily).toBe('Inter, sans-serif');
    expect(theme.borderRadius.small).toBe(2);

    // 验证 CSS 变量生成
    expect(css).toContain('#1890ff');
    expect(css).toContain('Inter, sans-serif');
    expect(css).toContain('2px');

    // 验证 Dashboard 主题转换
    expect(dashboardTheme.colors.primary).toBe('#1890ff');
    expect(dashboardTheme.customCss).toContain('box-shadow');
  });

  it('dark mode with custom overrides', () => {
    const config: EmbedThemeConfig = {
      mode: 'dark',
      primaryColor: '#00bcd4', // 自定义主色
    };

    const theme = resolveTheme(config);

    // 主色使用自定义值
    expect(theme.colors.primary).toBe('#00bcd4');
    // 其他颜色使用暗色主题默认值
    expect(theme.colors.background).not.toBe('#ffffff');
    expect(theme.mode).toBe('dark');
  });
});
