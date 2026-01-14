/**
 * 仪表板全屏模式组件
 * 提供全屏查看、演示模式和自动轮播功能
 */

import React, { useState, useEffect, useCallback, useRef } from 'react';
import {
  Box,
  Button,
  SpaceBetween,
  StatusIndicator,
  Select,
  Toggle,
} from '@cloudscape-design/components';

export interface FullscreenConfig {
  /** 自动轮播间隔（秒） */
  autoRotateInterval?: number;
  /** 是否显示控制栏 */
  showControls?: boolean;
  /** 控制栏自动隐藏延迟（毫秒） */
  controlsHideDelay?: number;
  /** 是否显示时间戳 */
  showTimestamp?: boolean;
  /** 是否启用键盘快捷键 */
  enableKeyboard?: boolean;
  /** 背景颜色 */
  backgroundColor?: string;
}

export interface DashboardFullscreenProps {
  /** 子内容（仪表板内容） */
  children: React.ReactNode;
  /** 仪表板标题 */
  title?: string;
  /** 全屏配置 */
  config?: FullscreenConfig;
  /** 多页面列表（用于轮播） */
  pages?: { id: string; name: string }[];
  /** 当前页面索引 */
  currentPageIndex?: number;
  /** 页面切换回调 */
  onPageChange?: (index: number) => void;
  /** 退出全屏回调 */
  onExit?: () => void;
  /** 刷新数据回调 */
  onRefresh?: () => void;
}

export function DashboardFullscreen({
  children,
  title,
  config = {},
  pages = [],
  currentPageIndex = 0,
  onPageChange,
  onExit,
  onRefresh,
}: DashboardFullscreenProps) {
  const {
    autoRotateInterval = 0,
    showControls = true,
    controlsHideDelay = 3000,
    showTimestamp = true,
    enableKeyboard = true,
    backgroundColor = '#0f1b2a',
  } = config;

  const [isFullscreen, setIsFullscreen] = useState(false);
  const [controlsVisible, setControlsVisible] = useState(true);
  const [isAutoRotating, setIsAutoRotating] = useState(autoRotateInterval > 0);
  const [currentTime, setCurrentTime] = useState(new Date());
  const [rotateInterval, setRotateInterval] = useState(autoRotateInterval || 30);

  const containerRef = useRef<HTMLDivElement>(null);
  const controlsTimeoutRef = useRef<number | null>(null);
  const rotateTimeoutRef = useRef<number | null>(null);

  // 进入全屏模式
  const enterFullscreen = useCallback(async () => {
    try {
      if (containerRef.current) {
        await containerRef.current.requestFullscreen();
        setIsFullscreen(true);
      }
    } catch (error) {
      console.error('无法进入全屏模式:', error);
    }
  }, []);

  // 退出全屏模式
  const exitFullscreen = useCallback(async () => {
    try {
      if (document.fullscreenElement) {
        await document.exitFullscreen();
      }
      setIsFullscreen(false);
      onExit?.();
    } catch (error) {
      console.error('无法退出全屏模式:', error);
    }
  }, [onExit]);

  // 切换全屏
  const toggleFullscreen = useCallback(() => {
    if (isFullscreen) {
      exitFullscreen();
    } else {
      enterFullscreen();
    }
  }, [isFullscreen, enterFullscreen, exitFullscreen]);

  // 监听全屏状态变化
  useEffect(() => {
    const handleFullscreenChange = () => {
      setIsFullscreen(!!document.fullscreenElement);
    };

    document.addEventListener('fullscreenchange', handleFullscreenChange);
    return () => {
      document.removeEventListener('fullscreenchange', handleFullscreenChange);
    };
  }, []);

  // 更新时间
  useEffect(() => {
    if (showTimestamp) {
      const timer = setInterval(() => {
        setCurrentTime(new Date());
      }, 1000);
      return () => clearInterval(timer);
    }
  }, [showTimestamp]);

  // 自动轮播逻辑
  useEffect(() => {
    if (isAutoRotating && pages.length > 1 && rotateInterval > 0) {
      rotateTimeoutRef.current = window.setTimeout(() => {
        const nextIndex = (currentPageIndex + 1) % pages.length;
        onPageChange?.(nextIndex);
      }, rotateInterval * 1000);
    }

    return () => {
      if (rotateTimeoutRef.current) {
        clearTimeout(rotateTimeoutRef.current);
      }
    };
  }, [isAutoRotating, currentPageIndex, pages.length, rotateInterval, onPageChange]);

  // 控制栏自动隐藏
  const showControlsTemporarily = useCallback(() => {
    setControlsVisible(true);

    if (controlsTimeoutRef.current) {
      clearTimeout(controlsTimeoutRef.current);
    }

    if (controlsHideDelay > 0 && isFullscreen) {
      controlsTimeoutRef.current = window.setTimeout(() => {
        setControlsVisible(false);
      }, controlsHideDelay);
    }
  }, [controlsHideDelay, isFullscreen]);

  // 鼠标移动显示控制栏
  const handleMouseMove = useCallback(() => {
    if (isFullscreen) {
      showControlsTemporarily();
    }
  }, [isFullscreen, showControlsTemporarily]);

  // 键盘快捷键
  useEffect(() => {
    if (!enableKeyboard) return;

    const handleKeyDown = (e: KeyboardEvent) => {
      switch (e.key) {
        case 'Escape':
          if (isFullscreen) {
            exitFullscreen();
          }
          break;
        case 'f':
        case 'F':
          if (!e.ctrlKey && !e.metaKey) {
            toggleFullscreen();
          }
          break;
        case 'ArrowLeft':
          if (pages.length > 1) {
            const prevIndex = (currentPageIndex - 1 + pages.length) % pages.length;
            onPageChange?.(prevIndex);
          }
          break;
        case 'ArrowRight':
          if (pages.length > 1) {
            const nextIndex = (currentPageIndex + 1) % pages.length;
            onPageChange?.(nextIndex);
          }
          break;
        case ' ':
          e.preventDefault();
          setIsAutoRotating(prev => !prev);
          break;
        case 'r':
        case 'R':
          if (!e.ctrlKey && !e.metaKey) {
            onRefresh?.();
          }
          break;
      }
    };

    document.addEventListener('keydown', handleKeyDown);
    return () => {
      document.removeEventListener('keydown', handleKeyDown);
    };
  }, [enableKeyboard, isFullscreen, pages.length, currentPageIndex, onPageChange, onRefresh, exitFullscreen, toggleFullscreen]);

  // 切换到指定页面
  const goToPage = (index: number) => {
    onPageChange?.(index);
  };

  // 轮播间隔选项
  const intervalOptions = [
    { value: '10', label: '10 秒' },
    { value: '30', label: '30 秒' },
    { value: '60', label: '1 分钟' },
    { value: '120', label: '2 分钟' },
    { value: '300', label: '5 分钟' },
  ];

  return (
    <div
      ref={containerRef}
      onMouseMove={handleMouseMove}
      style={{
        width: '100%',
        height: isFullscreen ? '100vh' : '100%',
        backgroundColor: isFullscreen ? backgroundColor : 'transparent',
        position: 'relative',
        overflow: 'hidden',
      }}
    >
      {/* 顶部控制栏 */}
      {showControls && (
        <div
          style={{
            position: isFullscreen ? 'fixed' : 'absolute',
            top: 0,
            left: 0,
            right: 0,
            zIndex: 1000,
            background: isFullscreen
              ? 'linear-gradient(to bottom, rgba(0,0,0,0.8) 0%, rgba(0,0,0,0) 100%)'
              : 'transparent',
            padding: '12px 20px',
            transition: 'opacity 0.3s ease',
            opacity: controlsVisible ? 1 : 0,
            pointerEvents: controlsVisible ? 'auto' : 'none',
          }}
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            {/* 左侧：标题和时间 */}
            <SpaceBetween direction="horizontal" size="m">
              {title && (
                <Box
                  fontSize="heading-l"
                  fontWeight="bold"
                  color={isFullscreen ? 'inherit' : undefined}
                >
                  <span style={{ color: isFullscreen ? '#fff' : 'inherit' }}>{title}</span>
                </Box>
              )}
              {showTimestamp && (
                <Box color={isFullscreen ? 'inherit' : 'text-body-secondary'}>
                  <span style={{ color: isFullscreen ? 'rgba(255,255,255,0.7)' : 'inherit' }}>
                    {currentTime.toLocaleString()}
                  </span>
                </Box>
              )}
            </SpaceBetween>

            {/* 右侧：控制按钮 */}
            <SpaceBetween direction="horizontal" size="xs">
              {/* 页面指示器 */}
              {pages.length > 1 && (
                <SpaceBetween direction="horizontal" size="xxs">
                  {pages.map((page, index) => (
                    <button
                      key={page.id}
                      onClick={() => goToPage(index)}
                      title={page.name}
                      style={{
                        width: '12px',
                        height: '12px',
                        borderRadius: '50%',
                        border: 'none',
                        cursor: 'pointer',
                        backgroundColor: index === currentPageIndex
                          ? '#0972d3'
                          : isFullscreen
                            ? 'rgba(255,255,255,0.3)'
                            : 'rgba(0,0,0,0.2)',
                        transition: 'background-color 0.2s',
                      }}
                    />
                  ))}
                </SpaceBetween>
              )}

              {/* 自动轮播控制 */}
              {pages.length > 1 && (
                <>
                  <Toggle
                    checked={isAutoRotating}
                    onChange={({ detail }) => setIsAutoRotating(detail.checked)}
                  >
                    <span style={{ color: isFullscreen ? '#fff' : 'inherit' }}>自动轮播</span>
                  </Toggle>
                  {isAutoRotating && (
                    <Select
                      selectedOption={{ value: String(rotateInterval), label: `${rotateInterval}秒` }}
                      onChange={({ detail }) => setRotateInterval(Number(detail.selectedOption.value))}
                      options={intervalOptions}
                    />
                  )}
                </>
              )}

              {/* 刷新按钮 */}
              <Button
                iconName="refresh"
                variant={isFullscreen ? 'normal' : 'icon'}
                onClick={onRefresh}
              />

              {/* 全屏切换按钮 */}
              <Button
                iconName={isFullscreen ? 'close' : 'expand'}
                variant={isFullscreen ? 'normal' : 'icon'}
                onClick={toggleFullscreen}
              >
                {isFullscreen ? '退出全屏' : ''}
              </Button>
            </SpaceBetween>
          </div>
        </div>
      )}

      {/* 仪表板内容 */}
      <div
        style={{
          width: '100%',
          height: '100%',
          paddingTop: showControls && !isFullscreen ? '60px' : 0,
          boxSizing: 'border-box',
        }}
      >
        {children}
      </div>

      {/* 底部状态栏（全屏模式） */}
      {isFullscreen && controlsVisible && (
        <div
          style={{
            position: 'fixed',
            bottom: 0,
            left: 0,
            right: 0,
            padding: '8px 20px',
            background: 'linear-gradient(to top, rgba(0,0,0,0.8) 0%, rgba(0,0,0,0) 100%)',
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            color: 'rgba(255,255,255,0.7)',
            fontSize: '12px',
          }}
        >
          <SpaceBetween direction="horizontal" size="s">
            <span>按 F 切换全屏</span>
            <span>按 ESC 退出</span>
            {pages.length > 1 && (
              <>
                <span>← → 切换页面</span>
                <span>空格 暂停/继续轮播</span>
              </>
            )}
            <span>R 刷新数据</span>
          </SpaceBetween>

          {isAutoRotating && pages.length > 1 && (
            <StatusIndicator type="in-progress">
              自动轮播中 ({rotateInterval}s)
            </StatusIndicator>
          )}
        </div>
      )}
    </div>
  );
}

/**
 * 全屏模式触发按钮
 */
export interface FullscreenTriggerProps {
  onClick: () => void;
  disabled?: boolean;
}

export function FullscreenTrigger({ onClick, disabled }: FullscreenTriggerProps) {
  return (
    <Button
      iconName="expand"
      variant="icon"
      onClick={onClick}
      disabled={disabled}
      ariaLabel="进入全屏模式"
    />
  );
}

/**
 * 使用全屏功能的 Hook
 */
export function useFullscreen(elementRef: React.RefObject<HTMLElement>) {
  const [isFullscreen, setIsFullscreen] = useState(false);

  const enterFullscreen = useCallback(async () => {
    if (elementRef.current) {
      try {
        await elementRef.current.requestFullscreen();
        setIsFullscreen(true);
      } catch (error) {
        console.error('无法进入全屏:', error);
      }
    }
  }, [elementRef]);

  const exitFullscreen = useCallback(async () => {
    if (document.fullscreenElement) {
      try {
        await document.exitFullscreen();
        setIsFullscreen(false);
      } catch (error) {
        console.error('无法退出全屏:', error);
      }
    }
  }, []);

  const toggleFullscreen = useCallback(() => {
    if (isFullscreen) {
      exitFullscreen();
    } else {
      enterFullscreen();
    }
  }, [isFullscreen, enterFullscreen, exitFullscreen]);

  useEffect(() => {
    const handleChange = () => {
      setIsFullscreen(!!document.fullscreenElement);
    };

    document.addEventListener('fullscreenchange', handleChange);
    return () => {
      document.removeEventListener('fullscreenchange', handleChange);
    };
  }, []);

  return {
    isFullscreen,
    enterFullscreen,
    exitFullscreen,
    toggleFullscreen,
    isSupported: !!document.fullscreenEnabled,
  };
}
