/**
 * 分享权限选择器组件
 * 用于选择和显示分享权限级别
 */

import {
  Select,
  SelectProps,
  SpaceBetween,
  Box,
  Icon,
} from '@cloudscape-design/components';
import type { SharePermissionLevel } from '@/services/collaboration.service';

// 权限选项配置
const PERMISSION_OPTIONS: Array<{
  value: SharePermissionLevel;
  label: string;
  description: string;
  iconName: 'view-full' | 'edit' | 'settings';
}> = [
  {
    value: 'view',
    label: '查看',
    description: '可以查看内容，但无法编辑',
    iconName: 'view-full',
  },
  {
    value: 'edit',
    label: '编辑',
    description: '可以查看和编辑内容',
    iconName: 'edit',
  },
  {
    value: 'admin',
    label: '管理',
    description: '完全控制权，包括管理分享设置',
    iconName: 'settings',
  },
];

export interface SharePermissionsProps {
  /** 当前选中的权限级别 */
  value: SharePermissionLevel;
  /** 权限变更回调 */
  onChange: (permission: SharePermissionLevel) => void;
  /** 是否禁用 */
  disabled?: boolean;
  /** 可选的权限级别，用于限制可选范围 */
  availablePermissions?: SharePermissionLevel[];
  /** 是否显示描述 */
  showDescription?: boolean;
  /** 尺寸 */
  size?: 'small' | 'normal';
}

/**
 * 分享权限选择器
 */
export default function SharePermissions({
  value,
  onChange,
  disabled = false,
  availablePermissions,
  showDescription = false,
  size: _size = 'normal',
}: SharePermissionsProps) {
  const options = PERMISSION_OPTIONS.filter(
    (opt) => !availablePermissions || availablePermissions.includes(opt.value)
  );

  const selectedOption = options.find((opt) => opt.value === value);

  const selectOptions: SelectProps.Option[] = options.map((opt) => ({
    value: opt.value,
    label: opt.label,
    description: showDescription ? opt.description : undefined,
    labelTag: opt.value === 'admin' ? '最高权限' : undefined,
  }));

  return (
    <Select
      selectedOption={
        selectedOption
          ? {
              value: selectedOption.value,
              label: selectedOption.label,
              description: showDescription ? selectedOption.description : undefined,
            }
          : null
      }
      onChange={({ detail }) => {
        if (detail.selectedOption?.value) {
          onChange(detail.selectedOption.value as SharePermissionLevel);
        }
      }}
      options={selectOptions}
      disabled={disabled}
      placeholder="选择权限"
    />
  );
}

// 权限标签组件（用于只读显示）
export interface PermissionBadgeProps {
  permission: SharePermissionLevel;
  size?: 'small' | 'normal';
}

export function PermissionBadge({ permission, size = 'normal' }: PermissionBadgeProps) {
  const option = PERMISSION_OPTIONS.find((opt) => opt.value === permission);

  if (!option) return null;

  const colorMap: Record<SharePermissionLevel, string> = {
    view: 'var(--color-text-status-info)',
    edit: 'var(--color-text-status-warning)',
    admin: 'var(--color-text-status-success)',
  };

  return (
    <SpaceBetween direction="horizontal" size="xxs">
      <span style={{ color: colorMap[permission] }}>
        <Icon name={option.iconName} size={size} />
      </span>
      <Box fontSize={size === 'small' ? 'body-s' : 'body-m'}>
        {option.label}
      </Box>
    </SpaceBetween>
  );
}

// 获取权限显示文本
export function getPermissionLabel(permission: SharePermissionLevel): string {
  const option = PERMISSION_OPTIONS.find((opt) => opt.value === permission);
  return option?.label || permission;
}

// 获取权限描述
export function getPermissionDescription(permission: SharePermissionLevel): string {
  const option = PERMISSION_OPTIONS.find((opt) => opt.value === permission);
  return option?.description || '';
}
