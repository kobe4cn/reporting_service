/**
 * 主题提供者
 * 负责主题的解析、合并和应用
 */

import type {
  EmbedThemeConfig,
  ResolvedTheme,
} from '../types';
import type { ThemeColors, Typography, DashboardTheme } from '@/types/dashboard';
import { DASHBOARD_THEMES } from '@/types/dashboard';
import { lightPalette, darkPalette } from '@/components/charts/chartTheme';
import { DEFAULT_THEME_CONFIG } from './EmbedConfig';

// ============================================================================
// 预定义主题
// ============================================================================

/** 浅色主题颜色 */
const LIGHT_COLORS: ThemeColors = {
  primary: '#0972d3',
  secondary: '#5f6b7a',
  background: '#ffffff',
  surface: '#f9fafb',
  text: '#000716',
  textSecondary: '#5f6b7a',
  border: '#e9ebed',
  success: '#037f0c',
  warning: '#8d6605',
  error: '#d91515',
  info: '#0972d3',
  chartPalette: lightPalette,
};

/** 深色主题颜色 */
const DARK_COLORS: ThemeColors = {
  primary: '#539fe5',
  secondary: '#8d99a8',
  background: '#0f1b2a',
  surface: '#192534',
  text: '#d1d5db',
  textSecondary: '#8d99a8',
  border: '#354150',
  success: '#29ad32',
  warning: '#e0ca57',
  error: '#eb6f6f',
  info: '#539fe5',
  chartPalette: darkPalette,
};

/** 默认排版 */
const DEFAULT_TYPOGRAPHY: Typography = {
  fontFamily: '"Amazon Ember", "Helvetica Neue", Roboto, Arial, sans-serif',
  fontSize: {
    small: 12,
    medium: 14,
    large: 16,
    xlarge: 20,
  },
  fontWeight: {
    normal: 400,
    medium: 500,
    bold: 700,
  },
  lineHeight: 1.5,
};

/** 默认圆角 */
const DEFAULT_BORDER_RADIUS = {
  small: 4,
  medium: 8,
  large: 12,
};

// ============================================================================
// 主题解析函数
// ============================================================================

/**
 * 检测系统暗色模式
 */
export function detectSystemDarkMode(): boolean {
  if (typeof window === 'undefined') {
    return false;
  }
  return window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? false;
}

/**
 * 解析颜色值
 * 如果是有效颜色则返回，否则返回默认值
 */
function resolveColor(color: string | undefined, defaultColor: string): string {
  if (!color) {
    return defaultColor;
  }
  return color;
}

/**
 * 解析主题配置为完整主题
 */
export function resolveTheme(config?: EmbedThemeConfig): ResolvedTheme {
  // 确定主题模式
  let mode: 'light' | 'dark' = 'light';
  if (config?.mode === 'dark') {
    mode = 'dark';
  } else if (config?.mode === 'auto') {
    mode = detectSystemDarkMode() ? 'dark' : 'light';
  }

  // 选择基础颜色
  const baseColors = mode === 'dark' ? DARK_COLORS : LIGHT_COLORS;

  // 合并用户自定义颜色
  const colors: ThemeColors = {
    primary: resolveColor(config?.primaryColor, baseColors.primary),
    secondary: resolveColor(config?.secondaryColor, baseColors.secondary),
    background: resolveColor(config?.backgroundColor, baseColors.background),
    surface: resolveColor(config?.surfaceColor, baseColors.surface),
    text: resolveColor(config?.textColor, baseColors.text),
    textSecondary: baseColors.textSecondary,
    border: resolveColor(config?.borderColor, baseColors.border),
    success: baseColors.success,
    warning: baseColors.warning,
    error: baseColors.error,
    info: baseColors.info,
    chartPalette: config?.chartPalette ?? baseColors.chartPalette,
  };

  // 合并排版
  const typography: Typography = {
    fontFamily: config?.fontFamily ?? DEFAULT_TYPOGRAPHY.fontFamily,
    fontSize: {
      small: config?.fontSize?.small ?? DEFAULT_TYPOGRAPHY.fontSize.small,
      medium: config?.fontSize?.medium ?? DEFAULT_TYPOGRAPHY.fontSize.medium,
      large: config?.fontSize?.large ?? DEFAULT_TYPOGRAPHY.fontSize.large,
      xlarge: config?.fontSize?.xlarge ?? DEFAULT_TYPOGRAPHY.fontSize.xlarge,
    },
    fontWeight: DEFAULT_TYPOGRAPHY.fontWeight,
    lineHeight: DEFAULT_TYPOGRAPHY.lineHeight,
  };

  // 合并圆角
  const borderRadius = {
    small: config?.borderRadius?.small ?? DEFAULT_BORDER_RADIUS.small,
    medium: config?.borderRadius?.medium ?? DEFAULT_BORDER_RADIUS.medium,
    large: config?.borderRadius?.large ?? DEFAULT_BORDER_RADIUS.large,
  };

  return {
    mode,
    colors,
    typography,
    borderRadius,
    customCss: config?.customCss,
  };
}

/**
 * 转换为 Dashboard 主题格式
 */
export function toDashboardTheme(resolved: ResolvedTheme): DashboardTheme {
  return {
    name: resolved.mode === 'dark' ? 'Custom Dark' : 'Custom Light',
    colors: resolved.colors,
    typography: resolved.typography,
    customCss: resolved.customCss,
  };
}

// ============================================================================
// CSS 变量生成
// ============================================================================

/**
 * 生成 CSS 变量
 */
export function generateCSSVariables(theme: ResolvedTheme): string {
  const vars: Record<string, string> = {
    // 颜色
    '--if-color-primary': theme.colors.primary,
    '--if-color-secondary': theme.colors.secondary,
    '--if-color-background': theme.colors.background,
    '--if-color-surface': theme.colors.surface,
    '--if-color-text': theme.colors.text,
    '--if-color-text-secondary': theme.colors.textSecondary,
    '--if-color-border': theme.colors.border,
    '--if-color-success': theme.colors.success,
    '--if-color-warning': theme.colors.warning,
    '--if-color-error': theme.colors.error,
    '--if-color-info': theme.colors.info,

    // 排版
    '--if-font-family': theme.typography.fontFamily,
    '--if-font-size-small': `${theme.typography.fontSize.small}px`,
    '--if-font-size-medium': `${theme.typography.fontSize.medium}px`,
    '--if-font-size-large': `${theme.typography.fontSize.large}px`,
    '--if-font-size-xlarge': `${theme.typography.fontSize.xlarge}px`,
    '--if-font-weight-normal': String(theme.typography.fontWeight.normal),
    '--if-font-weight-medium': String(theme.typography.fontWeight.medium),
    '--if-font-weight-bold': String(theme.typography.fontWeight.bold),
    '--if-line-height': String(theme.typography.lineHeight),

    // 圆角
    '--if-border-radius-small': `${theme.borderRadius.small}px`,
    '--if-border-radius-medium': `${theme.borderRadius.medium}px`,
    '--if-border-radius-large': `${theme.borderRadius.large}px`,
  };

  // 图表调色板
  theme.colors.chartPalette.forEach((color, index) => {
    vars[`--if-chart-color-${index + 1}`] = color;
  });

  return Object.entries(vars)
    .map(([key, value]) => `${key}: ${value};`)
    .join('\n');
}

/**
 * 生成完整的主题样式
 */
export function generateThemeStyles(theme: ResolvedTheme, selector: string = ':root'): string {
  const cssVars = generateCSSVariables(theme);

  let styles = `
${selector} {
  ${cssVars}
}

.insightflow-embed {
  font-family: var(--if-font-family);
  font-size: var(--if-font-size-medium);
  line-height: var(--if-line-height);
  color: var(--if-color-text);
  background-color: var(--if-color-background);
}

.insightflow-embed * {
  box-sizing: border-box;
}
`;

  // 添加自定义 CSS
  if (theme.customCss) {
    styles += `\n${theme.customCss}`;
  }

  return styles;
}

// ============================================================================
// ThemeProvider 类
// ============================================================================

/**
 * 主题提供者
 * 管理主题的应用和更新
 */
export class ThemeProvider {
  private config: EmbedThemeConfig;
  private resolvedTheme: ResolvedTheme;
  private styleElement: HTMLStyleElement | null = null;
  private mediaQueryList: MediaQueryList | null = null;
  private systemThemeHandler: ((e: MediaQueryListEvent) => void) | null = null;
  private containerId: string;

  constructor(config?: EmbedThemeConfig, containerId: string = 'insightflow-root') {
    this.config = config ?? DEFAULT_THEME_CONFIG;
    this.containerId = containerId;
    this.resolvedTheme = resolveTheme(this.config);
  }

  /**
   * 获取当前解析后的主题
   */
  getTheme(): ResolvedTheme {
    return this.resolvedTheme;
  }

  /**
   * 获取 Dashboard 主题格式
   */
  getDashboardTheme(): DashboardTheme {
    return toDashboardTheme(this.resolvedTheme);
  }

  /**
   * 获取当前主题模式
   */
  getMode(): 'light' | 'dark' {
    return this.resolvedTheme.mode;
  }

  /**
   * 更新主题配置
   */
  updateConfig(config: Partial<EmbedThemeConfig>): void {
    this.config = { ...this.config, ...config };
    this.resolvedTheme = resolveTheme(this.config);
    this.applyStyles();
  }

  /**
   * 应用主题样式到 DOM
   */
  applyStyles(): void {
    if (typeof document === 'undefined') {
      return;
    }

    const styleId = `insightflow-theme-${this.containerId}`;

    // 移除旧样式
    const existingStyle = document.getElementById(styleId);
    if (existingStyle) {
      existingStyle.remove();
    }

    // 创建新样式
    this.styleElement = document.createElement('style');
    this.styleElement.id = styleId;
    this.styleElement.textContent = generateThemeStyles(
      this.resolvedTheme,
      `#${this.containerId}`
    );
    document.head.appendChild(this.styleElement);
  }

  /**
   * 监听系统主题变化
   */
  watchSystemTheme(): () => void {
    if (typeof window === 'undefined' || this.config.mode !== 'auto') {
      return () => {};
    }

    this.mediaQueryList = window.matchMedia('(prefers-color-scheme: dark)');

    this.systemThemeHandler = (e: MediaQueryListEvent) => {
      this.resolvedTheme = resolveTheme(this.config);
      this.applyStyles();
    };

    this.mediaQueryList.addEventListener('change', this.systemThemeHandler);

    return () => {
      if (this.mediaQueryList && this.systemThemeHandler) {
        this.mediaQueryList.removeEventListener('change', this.systemThemeHandler);
      }
    };
  }

  /**
   * 获取 CSS 变量对象
   */
  getCSSVariables(): Record<string, string> {
    const vars = generateCSSVariables(this.resolvedTheme);
    const result: Record<string, string> = {};

    vars.split('\n').forEach(line => {
      const match = line.match(/^(--[\w-]+):\s*(.+);$/);
      if (match) {
        result[match[1]] = match[2];
      }
    });

    return result;
  }

  /**
   * 获取图表主题配置
   * 用于 ECharts
   */
  getChartTheme(): {
    color: string[];
    backgroundColor: string;
    textStyle: {
      color: string;
      fontFamily: string;
    };
  } {
    return {
      color: this.resolvedTheme.colors.chartPalette,
      backgroundColor: 'transparent',
      textStyle: {
        color: this.resolvedTheme.colors.text,
        fontFamily: this.resolvedTheme.typography.fontFamily,
      },
    };
  }

  /**
   * 清理资源
   */
  destroy(): void {
    if (this.styleElement) {
      this.styleElement.remove();
      this.styleElement = null;
    }

    if (this.mediaQueryList && this.systemThemeHandler) {
      this.mediaQueryList.removeEventListener('change', this.systemThemeHandler);
      this.mediaQueryList = null;
      this.systemThemeHandler = null;
    }
  }
}

// ============================================================================
// 工厂函数和单例
// ============================================================================

/** 全局主题提供者实例 */
let globalThemeProvider: ThemeProvider | null = null;

/**
 * 获取全局主题提供者
 */
export function getThemeProvider(): ThemeProvider {
  if (!globalThemeProvider) {
    globalThemeProvider = new ThemeProvider();
  }
  return globalThemeProvider;
}

/**
 * 创建主题提供者
 */
export function createThemeProvider(
  config?: EmbedThemeConfig,
  containerId?: string
): ThemeProvider {
  return new ThemeProvider(config, containerId);
}

/**
 * 初始化全局主题
 */
export function initializeTheme(
  config?: EmbedThemeConfig,
  containerId?: string
): ThemeProvider {
  if (globalThemeProvider) {
    globalThemeProvider.destroy();
  }
  globalThemeProvider = new ThemeProvider(config, containerId);
  globalThemeProvider.applyStyles();
  globalThemeProvider.watchSystemTheme();
  return globalThemeProvider;
}

/**
 * 清理全局主题
 */
export function clearTheme(): void {
  if (globalThemeProvider) {
    globalThemeProvider.destroy();
    globalThemeProvider = null;
  }
}
