/**
 * 图片 Widget 组件
 * 显示图片内容
 */

import React, { useState } from 'react';
import { Input, FormField, SpaceBetween } from '@cloudscape-design/components';
import type { WidgetLayout, ImageConfig } from '@/types';
import { useUIStore } from '@/stores';

export interface ImageWidgetProps {
  widget: WidgetLayout;
  width: number;
  height: number;
  isEditing?: boolean;
  onConfigChange?: (config: Partial<ImageConfig>) => void;
}

/**
 * 图片 Widget 组件
 */
export const ImageWidget: React.FC<ImageWidgetProps> = ({
  widget,
  width,
  height,
  isEditing = false,
  onConfigChange,
}) => {
  const { resolvedTheme } = useUIStore();
  const config = widget.config as ImageConfig | undefined;
  const [imageError, setImageError] = useState(false);

  // 计算内容区域高度（减去头部）
  const contentHeight = height - 48;

  // 图片样式
  const objectFit = config?.objectFit || 'contain';

  // 编辑模式：显示 URL 输入框
  if (isEditing && !config?.src) {
    return (
      <div
        style={{
          height: contentHeight,
          padding: 16,
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
        }}
      >
        <SpaceBetween size="m">
          <div style={{ fontSize: 48, opacity: 0.5 }}>🖼️</div>
          <FormField label="图片 URL">
            <Input
              value={config?.src || ''}
              onChange={(e) => onConfigChange?.({ src: e.detail.value })}
              placeholder="输入图片地址..."
            />
          </FormField>
        </SpaceBetween>
      </div>
    );
  }

  // 图片加载错误
  if (imageError || !config?.src) {
    return (
      <div
        style={{
          height: contentHeight,
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          color: resolvedTheme === 'dark' ? '#5f6b7a' : '#9ba7b6',
        }}
      >
        <div style={{ fontSize: 48, opacity: 0.5, marginBottom: 8 }}>🖼️</div>
        <div style={{ fontSize: 14 }}>
          {imageError ? '图片加载失败' : '请配置图片'}
        </div>
      </div>
    );
  }

  return (
    <div
      style={{
        height: contentHeight,
        padding: config?.padding || 0,
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        overflow: 'hidden',
      }}
    >
      <img
        src={config.src}
        alt={config.alt || '图片'}
        style={{
          maxWidth: '100%',
          maxHeight: '100%',
          objectFit,
          borderRadius: config?.borderRadius || 0,
        }}
        onError={() => setImageError(true)}
      />
    </div>
  );
};

export default ImageWidget;
