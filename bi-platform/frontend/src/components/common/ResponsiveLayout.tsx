/**
 * 响应式布局组件
 * 提供移动端适配和自适应布局能力
 */

import React, { useState, useEffect, useCallback, createContext, useContext } from 'react';
import { Box, Grid, SpaceBetween, Button, Icon } from '@cloudscape-design/components';

// 断点配置（与 Cloudscape 保持一致）
export const BREAKPOINTS = {
  xs: 0,      // 手机竖屏
  sm: 576,    // 手机横屏
  md: 768,    // 平板竖屏
  lg: 992,    // 平板横屏/小桌面
  xl: 1200,   // 桌面
  xxl: 1400,  // 大桌面
} as const;

export type Breakpoint = keyof typeof BREAKPOINTS;

// 设备类型
export type DeviceType = 'mobile' | 'tablet' | 'desktop';

// 方向
export type Orientation = 'portrait' | 'landscape';

// 响应式上下文
export interface ResponsiveContextValue {
  breakpoint: Breakpoint;
  deviceType: DeviceType;
  orientation: Orientation;
  width: number;
  height: number;
  isMobile: boolean;
  isTablet: boolean;
  isDesktop: boolean;
  isPortrait: boolean;
  isLandscape: boolean;
  isTouchDevice: boolean;
}

const ResponsiveContext = createContext<ResponsiveContextValue | null>(null);

/**
 * 响应式上下文提供者
 */
export function ResponsiveProvider({ children }: { children: React.ReactNode }) {
  const [state, setState] = useState<ResponsiveContextValue>(() => getResponsiveState());

  useEffect(() => {
    const handleResize = () => {
      setState(getResponsiveState());
    };

    // 使用 ResizeObserver 进行更精确的尺寸监听
    const resizeObserver = new ResizeObserver(handleResize);
    resizeObserver.observe(document.body);

    // 同时监听 window resize 以处理方向变化
    window.addEventListener('resize', handleResize);
    window.addEventListener('orientationchange', handleResize);

    return () => {
      resizeObserver.disconnect();
      window.removeEventListener('resize', handleResize);
      window.removeEventListener('orientationchange', handleResize);
    };
  }, []);

  return (
    <ResponsiveContext.Provider value={state}>
      {children}
    </ResponsiveContext.Provider>
  );
}

/**
 * 获取当前响应式状态
 */
function getResponsiveState(): ResponsiveContextValue {
  const width = window.innerWidth;
  const height = window.innerHeight;

  const breakpoint = getBreakpoint(width);
  const deviceType = getDeviceType(breakpoint);
  const orientation: Orientation = width > height ? 'landscape' : 'portrait';
  const isTouchDevice = 'ontouchstart' in window || navigator.maxTouchPoints > 0;

  return {
    breakpoint,
    deviceType,
    orientation,
    width,
    height,
    isMobile: deviceType === 'mobile',
    isTablet: deviceType === 'tablet',
    isDesktop: deviceType === 'desktop',
    isPortrait: orientation === 'portrait',
    isLandscape: orientation === 'landscape',
    isTouchDevice,
  };
}

/**
 * 根据宽度获取断点
 */
function getBreakpoint(width: number): Breakpoint {
  if (width >= BREAKPOINTS.xxl) return 'xxl';
  if (width >= BREAKPOINTS.xl) return 'xl';
  if (width >= BREAKPOINTS.lg) return 'lg';
  if (width >= BREAKPOINTS.md) return 'md';
  if (width >= BREAKPOINTS.sm) return 'sm';
  return 'xs';
}

/**
 * 根据断点获取设备类型
 */
function getDeviceType(breakpoint: Breakpoint): DeviceType {
  if (breakpoint === 'xs' || breakpoint === 'sm') return 'mobile';
  if (breakpoint === 'md' || breakpoint === 'lg') return 'tablet';
  return 'desktop';
}

/**
 * 使用响应式状态的 Hook
 */
export function useResponsive(): ResponsiveContextValue {
  const context = useContext(ResponsiveContext);

  if (!context) {
    // 如果没有 Provider，返回默认状态
    return getResponsiveState();
  }

  return context;
}

/**
 * 媒体查询 Hook
 */
export function useMediaQuery(query: string): boolean {
  const [matches, setMatches] = useState(() => {
    if (typeof window !== 'undefined') {
      return window.matchMedia(query).matches;
    }
    return false;
  });

  useEffect(() => {
    const mediaQuery = window.matchMedia(query);
    const handler = (e: MediaQueryListEvent) => setMatches(e.matches);

    setMatches(mediaQuery.matches);
    mediaQuery.addEventListener('change', handler);

    return () => mediaQuery.removeEventListener('change', handler);
  }, [query]);

  return matches;
}

/**
 * 断点匹配 Hook
 */
export function useBreakpoint(breakpoint: Breakpoint): boolean {
  const { width } = useResponsive();
  return width >= BREAKPOINTS[breakpoint];
}

/**
 * 响应式值选择器
 */
export function useResponsiveValue<T>(values: Partial<Record<Breakpoint, T>>, defaultValue: T): T {
  const { breakpoint } = useResponsive();

  // 从当前断点向下查找匹配的值
  const breakpointOrder: Breakpoint[] = ['xxl', 'xl', 'lg', 'md', 'sm', 'xs'];
  const currentIndex = breakpointOrder.indexOf(breakpoint);

  for (let i = currentIndex; i < breakpointOrder.length; i++) {
    const bp = breakpointOrder[i];
    if (values[bp] !== undefined) {
      return values[bp] as T;
    }
  }

  return defaultValue;
}

/**
 * 响应式显示/隐藏组件
 */
export interface ShowProps {
  children: React.ReactNode;
  /** 仅在这些断点显示 */
  at?: Breakpoint | Breakpoint[];
  /** 在此断点及以上显示 */
  above?: Breakpoint;
  /** 在此断点及以下显示 */
  below?: Breakpoint;
  /** 仅在移动端显示 */
  mobile?: boolean;
  /** 仅在平板显示 */
  tablet?: boolean;
  /** 仅在桌面显示 */
  desktop?: boolean;
}

export function Show({
  children,
  at,
  above,
  below,
  mobile,
  tablet,
  desktop,
}: ShowProps) {
  const responsive = useResponsive();

  let show = true;

  if (at) {
    const breakpoints = Array.isArray(at) ? at : [at];
    show = breakpoints.includes(responsive.breakpoint);
  }

  if (above) {
    const breakpointOrder: Breakpoint[] = ['xs', 'sm', 'md', 'lg', 'xl', 'xxl'];
    const aboveIndex = breakpointOrder.indexOf(above);
    const currentIndex = breakpointOrder.indexOf(responsive.breakpoint);
    show = show && currentIndex >= aboveIndex;
  }

  if (below) {
    const breakpointOrder: Breakpoint[] = ['xs', 'sm', 'md', 'lg', 'xl', 'xxl'];
    const belowIndex = breakpointOrder.indexOf(below);
    const currentIndex = breakpointOrder.indexOf(responsive.breakpoint);
    show = show && currentIndex <= belowIndex;
  }

  if (mobile !== undefined) {
    show = show && (mobile ? responsive.isMobile : !responsive.isMobile);
  }

  if (tablet !== undefined) {
    show = show && (tablet ? responsive.isTablet : !responsive.isTablet);
  }

  if (desktop !== undefined) {
    show = show && (desktop ? responsive.isDesktop : !responsive.isDesktop);
  }

  return show ? <>{children}</> : null;
}

/**
 * 响应式隐藏组件
 */
export function Hide(props: ShowProps) {
  const { children, ...showProps } = props;
  const responsive = useResponsive();

  // 反转 Show 的逻辑
  let hide = false;

  if (showProps.at) {
    const breakpoints = Array.isArray(showProps.at) ? showProps.at : [showProps.at];
    hide = breakpoints.includes(responsive.breakpoint);
  }

  if (showProps.above) {
    const breakpointOrder: Breakpoint[] = ['xs', 'sm', 'md', 'lg', 'xl', 'xxl'];
    const aboveIndex = breakpointOrder.indexOf(showProps.above);
    const currentIndex = breakpointOrder.indexOf(responsive.breakpoint);
    hide = hide || currentIndex >= aboveIndex;
  }

  if (showProps.below) {
    const breakpointOrder: Breakpoint[] = ['xs', 'sm', 'md', 'lg', 'xl', 'xxl'];
    const belowIndex = breakpointOrder.indexOf(showProps.below);
    const currentIndex = breakpointOrder.indexOf(responsive.breakpoint);
    hide = hide || currentIndex <= belowIndex;
  }

  if (showProps.mobile) hide = hide || responsive.isMobile;
  if (showProps.tablet) hide = hide || responsive.isTablet;
  if (showProps.desktop) hide = hide || responsive.isDesktop;

  return hide ? null : <>{children}</>;
}

/**
 * 移动端侧边栏抽屉
 */
export interface MobileDrawerProps {
  children: React.ReactNode;
  isOpen: boolean;
  onClose: () => void;
  title?: string;
  position?: 'left' | 'right';
  width?: string;
}

export function MobileDrawer({
  children,
  isOpen,
  onClose,
  title,
  position = 'left',
  width = '280px',
}: MobileDrawerProps) {
  // 防止滚动穿透
  useEffect(() => {
    if (isOpen) {
      document.body.style.overflow = 'hidden';
    } else {
      document.body.style.overflow = '';
    }

    return () => {
      document.body.style.overflow = '';
    };
  }, [isOpen]);

  // ESC 键关闭
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && isOpen) {
        onClose();
      }
    };

    document.addEventListener('keydown', handleKeyDown);
    return () => document.removeEventListener('keydown', handleKeyDown);
  }, [isOpen, onClose]);

  return (
    <>
      {/* 遮罩层 */}
      <div
        onClick={onClose}
        style={{
          position: 'fixed',
          top: 0,
          left: 0,
          right: 0,
          bottom: 0,
          backgroundColor: 'rgba(0, 0, 0, 0.5)',
          zIndex: 999,
          opacity: isOpen ? 1 : 0,
          visibility: isOpen ? 'visible' : 'hidden',
          transition: 'opacity 0.3s ease, visibility 0.3s ease',
        }}
      />

      {/* 抽屉内容 */}
      <div
        style={{
          position: 'fixed',
          top: 0,
          [position]: 0,
          bottom: 0,
          width,
          backgroundColor: '#fff',
          zIndex: 1000,
          transform: isOpen ? 'translateX(0)' : `translateX(${position === 'left' ? '-100%' : '100%'})`,
          transition: 'transform 0.3s ease',
          display: 'flex',
          flexDirection: 'column',
          boxShadow: isOpen ? '0 0 20px rgba(0,0,0,0.2)' : 'none',
        }}
      >
        {/* 头部 */}
        <div
          style={{
            padding: '16px',
            borderBottom: '1px solid #e9ebed',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
          }}
        >
          {title && (
            <Box fontSize="heading-m" fontWeight="bold">
              {title}
            </Box>
          )}
          <Button
            iconName="close"
            variant="icon"
            onClick={onClose}
            ariaLabel="关闭"
          />
        </div>

        {/* 内容 */}
        <div
          style={{
            flex: 1,
            overflow: 'auto',
            padding: '16px',
          }}
        >
          {children}
        </div>
      </div>
    </>
  );
}

/**
 * 响应式容器
 * 根据屏幕尺寸自动调整内边距
 */
export interface ResponsiveContainerProps {
  children: React.ReactNode;
  className?: string;
  style?: React.CSSProperties;
}

export function ResponsiveContainer({ children, className, style }: ResponsiveContainerProps) {
  const { isMobile, isTablet } = useResponsive();

  const padding = isMobile ? '12px' : isTablet ? '16px' : '20px';

  return (
    <div
      className={className}
      style={{
        padding,
        maxWidth: '1600px',
        margin: '0 auto',
        ...style,
      }}
    >
      {children}
    </div>
  );
}

/**
 * 响应式网格
 */
export interface ResponsiveGridProps {
  children: React.ReactNode;
  /** 各断点的列数配置 */
  columns?: Partial<Record<Breakpoint, number>>;
  /** 默认列数 */
  defaultColumns?: number;
  /** 间距 */
  gap?: 'xxxs' | 'xxs' | 'xs' | 's' | 'm' | 'l' | 'xl' | 'xxl';
}

export function ResponsiveGrid({
  children,
  columns = { xs: 1, sm: 2, md: 2, lg: 3, xl: 4 },
  defaultColumns = 1,
  gap = 'm',
}: ResponsiveGridProps) {
  const columnCount = useResponsiveValue(columns, defaultColumns);

  // 将 gap 转换为 Grid 组件期望的格式
  const gapSizes: Record<string, 's' | 'm' | 'l' | 'xl' | 'xxl'> = {
    xxxs: 's',
    xxs: 's',
    xs: 's',
    s: 's',
    m: 'm',
    l: 'l',
    xl: 'xl',
    xxl: 'xxl',
  };

  const gridDefinition = Array(columnCount).fill({ colspan: Math.floor(12 / columnCount) });

  return (
    <Grid gridDefinition={gridDefinition} disableGutters>
      {React.Children.map(children, (child) => child)}
    </Grid>
  );
}

/**
 * 移动端底部操作栏
 */
export interface MobileBottomBarProps {
  children: React.ReactNode;
  visible?: boolean;
}

export function MobileBottomBar({ children, visible = true }: MobileBottomBarProps) {
  const { isMobile } = useResponsive();

  if (!isMobile || !visible) return null;

  return (
    <div
      style={{
        position: 'fixed',
        bottom: 0,
        left: 0,
        right: 0,
        backgroundColor: '#fff',
        borderTop: '1px solid #e9ebed',
        padding: '12px 16px',
        zIndex: 100,
        boxShadow: '0 -2px 8px rgba(0,0,0,0.1)',
      }}
    >
      <SpaceBetween direction="horizontal" size="xs">
        {children}
      </SpaceBetween>
    </div>
  );
}

/**
 * 触摸友好的按钮
 * 在移动设备上增大点击区域
 */
export interface TouchButtonProps {
  children: React.ReactNode;
  onClick?: () => void;
  disabled?: boolean;
  variant?: 'primary' | 'normal' | 'link';
  fullWidth?: boolean;
}

export function TouchButton({
  children,
  onClick,
  disabled,
  variant = 'normal',
  fullWidth = false,
}: TouchButtonProps) {
  const { isMobile, isTouchDevice } = useResponsive();

  const minHeight = isTouchDevice ? '44px' : undefined;
  const width = fullWidth ? '100%' : undefined;

  return (
    <Button
      variant={variant}
      onClick={onClick}
      disabled={disabled}
      fullWidth={fullWidth}
    >
      <span style={{ minHeight, display: 'inline-flex', alignItems: 'center', width }}>
        {children}
      </span>
    </Button>
  );
}
