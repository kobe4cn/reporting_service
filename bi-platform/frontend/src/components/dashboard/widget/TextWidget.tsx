/**
 * 文本 Widget 组件
 * 渲染富文本内容
 */

import React from 'react';
import type { WidgetLayout, TextConfig } from '@/types';
import { useUIStore } from '@/stores';

export interface TextWidgetProps {
  widget: WidgetLayout;
  width: number;
  height: number;
  isEditing?: boolean;
  onContentChange?: (content: string) => void;
}

/**
 * 文本 Widget 组件
 */
export const TextWidget: React.FC<TextWidgetProps> = ({
  widget,
  width,
  height,
  isEditing = false,
  onContentChange,
}) => {
  const { resolvedTheme } = useUIStore();
  const config = widget.config as TextConfig | undefined;

  // 计算内容区域高度（减去头部）
  const contentHeight = height - 48;

  // 样式计算
  const textStyle: React.CSSProperties = {
    fontSize: config?.fontSize || 14,
    fontWeight: config?.fontWeight || 'normal',
    fontStyle: config?.fontStyle || 'normal',
    textAlign: config?.textAlign || 'left',
    color: config?.textColor || (resolvedTheme === 'dark' ? '#d1d5db' : '#414d5c'),
    lineHeight: config?.lineHeight || 1.6,
  };

  const containerStyle: React.CSSProperties = {
    height: contentHeight,
    padding: config?.padding || 16,
    overflow: 'auto',
    backgroundColor: config?.backgroundColor || 'transparent',
  };

  // 编辑模式：可编辑文本区域
  if (isEditing) {
    return (
      <div style={containerStyle}>
        <textarea
          value={config?.content || ''}
          onChange={(e) => onContentChange?.(e.target.value)}
          placeholder="输入文本内容..."
          style={{
            ...textStyle,
            width: '100%',
            height: '100%',
            border: 'none',
            outline: 'none',
            resize: 'none',
            backgroundColor: 'transparent',
            fontFamily: 'inherit',
          }}
        />
      </div>
    );
  }

  // 预览模式：渲染 Markdown 或纯文本
  const content = config?.content || '';

  // 简单的 Markdown 渲染（支持基本格式）
  const renderContent = () => {
    if (config?.format === 'markdown') {
      // 基本 Markdown 处理
      const html = content
        // 标题
        .replace(/^### (.*$)/gm, '<h3>$1</h3>')
        .replace(/^## (.*$)/gm, '<h2>$1</h2>')
        .replace(/^# (.*$)/gm, '<h1>$1</h1>')
        // 粗体和斜体
        .replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
        .replace(/\*(.+?)\*/g, '<em>$1</em>')
        // 链接
        .replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2" target="_blank">$1</a>')
        // 代码
        .replace(/`([^`]+)`/g, '<code>$1</code>')
        // 换行
        .replace(/\n/g, '<br />');

      return (
        <div
          style={textStyle}
          dangerouslySetInnerHTML={{ __html: html }}
        />
      );
    }

    // 纯文本，保留换行
    return (
      <div style={textStyle}>
        {content.split('\n').map((line, i) => (
          <React.Fragment key={i}>
            {line}
            {i < content.split('\n').length - 1 && <br />}
          </React.Fragment>
        ))}
      </div>
    );
  };

  return (
    <div style={containerStyle}>
      {content ? (
        renderContent()
      ) : (
        <div
          style={{
            ...textStyle,
            color: resolvedTheme === 'dark' ? '#5f6b7a' : '#9ba7b6',
            fontStyle: 'italic',
          }}
        >
          暂无内容
        </div>
      )}
    </div>
  );
};

export default TextWidget;
