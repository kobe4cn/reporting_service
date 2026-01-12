/**
 * Widget 主渲染器
 * 根据 Widget 类型渲染对应的组件
 */

import React from 'react';
import type { WidgetLayout } from '@/types';
import { useUIStore } from '@/stores';
import { WidgetHeader } from './WidgetHeader';
import { ChartWidget } from './ChartWidget';
import { TableWidget } from './TableWidget';
import { KPIWidget } from './KPIWidget';
import { TextWidget } from './TextWidget';
import { ImageWidget } from './ImageWidget';
import { FilterWidget } from './FilterWidget';

export interface WidgetProps {
  widget: WidgetLayout;
  width: number;
  height: number;
  isEditing?: boolean;
  isSelected?: boolean;
  onConfigure?: () => void;
  onDelete?: () => void;
  onDuplicate?: () => void;
  onRefresh?: () => void;
}

/**
 * Widget 主渲染器
 */
export const Widget: React.FC<WidgetProps> = ({
  widget,
  width,
  height,
  isEditing = false,
  isSelected = false,
  onConfigure,
  onDelete,
  onDuplicate,
  onRefresh,
}) => {
  const { resolvedTheme } = useUIStore();

  // 根据类型渲染内容
  const renderContent = () => {
    const commonProps = {
      widget,
      width,
      height,
      isEditing,
    };

    switch (widget.type) {
      case 'chart':
        return <ChartWidget {...commonProps} />;

      case 'table':
        return <TableWidget {...commonProps} />;

      case 'kpi':
        return <KPIWidget {...commonProps} />;

      case 'text':
        return <TextWidget {...commonProps} />;

      case 'image':
        return <ImageWidget {...commonProps} />;

      case 'filter':
        return <FilterWidget {...commonProps} />;

      case 'container':
        // 容器类型：显示占位符（实际实现需要递归渲染子 Widget）
        return (
          <div
            style={{
              height: height - 48,
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              color: resolvedTheme === 'dark' ? '#5f6b7a' : '#9ba7b6',
              fontSize: 14,
            }}
          >
            容器组件（可嵌套其他组件）
          </div>
        );

      default:
        return (
          <div
            style={{
              height: height - 48,
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              color: resolvedTheme === 'dark' ? '#5f6b7a' : '#9ba7b6',
              fontSize: 14,
            }}
          >
            未知组件类型: {widget.type}
          </div>
        );
    }
  };

  // 获取 Widget 标题
  const getTitle = () => {
    if (widget.title) return widget.title;

    // 根据类型返回默认标题
    switch (widget.type) {
      case 'chart':
        return '图表';
      case 'table':
        return '数据表格';
      case 'kpi':
        return 'KPI 指标';
      case 'text':
        return '文本';
      case 'image':
        return '图片';
      case 'filter':
        return '筛选器';
      case 'container':
        return '容器';
      default:
        return '组件';
    }
  };

  return (
    <div
      style={{
        width: '100%',
        height: '100%',
        display: 'flex',
        flexDirection: 'column',
        backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#ffffff',
        borderRadius: 8,
        overflow: 'hidden',
      }}
    >
      {/* Widget 头部 */}
      <WidgetHeader
        title={getTitle()}
        subtitle={widget.subtitle}
        isEditing={isEditing}
        isSelected={isSelected}
        onConfigure={onConfigure}
        onDelete={onDelete}
        onDuplicate={onDuplicate}
        onRefresh={onRefresh}
      />

      {/* Widget 内容 */}
      {renderContent()}
    </div>
  );
};

export default Widget;
