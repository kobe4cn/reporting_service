/**
 * Widget 头部组件
 * 显示标题和操作按钮
 */

import React from 'react';
import { Button, ButtonDropdown, Box } from '@cloudscape-design/components';
import { useUIStore } from '@/stores';

export interface WidgetHeaderProps {
  title: string;
  subtitle?: string;
  isEditing: boolean;
  isSelected: boolean;
  onConfigure?: () => void;
  onDelete?: () => void;
  onDuplicate?: () => void;
  onRefresh?: () => void;
  onExport?: () => void;
}

/**
 * Widget 头部组件
 */
export const WidgetHeader: React.FC<WidgetHeaderProps> = ({
  title,
  subtitle,
  isEditing,
  isSelected,
  onConfigure,
  onDelete,
  onDuplicate,
  onRefresh,
  onExport,
}) => {
  const { resolvedTheme } = useUIStore();

  const menuItems = [
    ...(onConfigure ? [{ id: 'configure', text: '配置' }] : []),
    ...(onDuplicate ? [{ id: 'duplicate', text: '复制' }] : []),
    ...(onRefresh ? [{ id: 'refresh', text: '刷新' }] : []),
    ...(onExport ? [{ id: 'export', text: '导出' }] : []),
    ...(onDelete ? [{ id: 'delete', text: '删除' }] : []),
  ];

  const handleMenuClick = (itemId: string) => {
    switch (itemId) {
      case 'configure':
        onConfigure?.();
        break;
      case 'duplicate':
        onDuplicate?.();
        break;
      case 'refresh':
        onRefresh?.();
        break;
      case 'export':
        onExport?.();
        break;
      case 'delete':
        onDelete?.();
        break;
    }
  };

  return (
    <div
      style={{
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'space-between',
        padding: '8px 12px',
        borderBottom: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
        minHeight: 40,
      }}
    >
      {/* 标题区域 */}
      <div style={{ flex: 1, minWidth: 0 }}>
        <Box
          fontSize="body-m"
          fontWeight="bold"
          color="text-body-secondary"
        >
          {title}
        </Box>
        {subtitle && (
          <Box fontSize="body-s" color="text-status-inactive">
            {subtitle}
          </Box>
        )}
      </div>

      {/* 操作按钮 - 编辑模式或选中时显示 */}
      {(isEditing || isSelected) && menuItems.length > 0 && (
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: 4,
            opacity: isSelected ? 1 : 0,
            transition: 'opacity 0.2s ease',
          }}
          className="widget-actions"
        >
          {isEditing && onConfigure && (
            <Button
              variant="icon"
              iconName="settings"
              onClick={(e) => {
                e.stopPropagation();
                onConfigure();
              }}
              ariaLabel="配置"
            />
          )}
          <ButtonDropdown
            variant="icon"
            items={menuItems}
            onItemClick={(e) => {
              e.preventDefault();
              handleMenuClick(e.detail.id);
            }}
            ariaLabel="更多操作"
          />
        </div>
      )}
    </div>
  );
};

export default WidgetHeader;
