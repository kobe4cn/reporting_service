/**
 * Widget 内容区域组件
 * 包装实际的图表/表格/KPI等内容
 */

import React from 'react';
import { Spinner, Box } from '@cloudscape-design/components';
import { useUIStore } from '@/stores';

export interface WidgetContentProps {
  children: React.ReactNode;
  isLoading?: boolean;
  error?: string | null;
  isEmpty?: boolean;
  emptyMessage?: string;
  minHeight?: number;
}

/**
 * Widget 内容区域组件
 */
export const WidgetContent: React.FC<WidgetContentProps> = ({
  children,
  isLoading = false,
  error = null,
  isEmpty = false,
  emptyMessage = '暂无数据',
  minHeight = 200,
}) => {
  const { resolvedTheme } = useUIStore();

  // 加载状态
  if (isLoading) {
    return (
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          minHeight,
          padding: 16,
        }}
      >
        <Spinner size="large" />
      </div>
    );
  }

  // 错误状态
  if (error) {
    return (
      <div
        style={{
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          minHeight,
          padding: 16,
          textAlign: 'center',
        }}
      >
        <div
          style={{
            fontSize: 32,
            marginBottom: 8,
            opacity: 0.5,
          }}
        >
          ⚠️
        </div>
        <Box color="text-status-error" fontSize="body-s">
          {error}
        </Box>
      </div>
    );
  }

  // 空数据状态
  if (isEmpty) {
    return (
      <div
        style={{
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          minHeight,
          padding: 16,
          textAlign: 'center',
        }}
      >
        <div
          style={{
            fontSize: 32,
            marginBottom: 8,
            opacity: 0.5,
          }}
        >
          📭
        </div>
        <Box color="text-status-inactive" fontSize="body-s">
          {emptyMessage}
        </Box>
      </div>
    );
  }

  // 正常内容
  return (
    <div
      style={{
        flex: 1,
        padding: 12,
        overflow: 'auto',
        backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#ffffff',
      }}
    >
      {children}
    </div>
  );
};

export default WidgetContent;
