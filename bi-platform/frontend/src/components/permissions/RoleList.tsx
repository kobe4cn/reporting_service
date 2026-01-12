/**
 * 角色列表组件
 * 展示角色列表，支持搜索、筛选、排序和基本操作
 */

import { useState, useEffect, useCallback } from 'react';
import {
  Table,
  Box,
  SpaceBetween,
  Button,
  Header,
  Pagination,
  TextFilter,
  StatusIndicator,
  ButtonDropdown,
  Badge,
} from '@cloudscape-design/components';
import type { TableProps } from '@cloudscape-design/components';
import { permissionService } from '@/services/permission.service';
import type { Role, RoleListParams, RoleStatus, RoleType } from '@/types/permission';

interface RoleListProps {
  /** 选中角色时的回调 */
  onSelectRole?: (role: Role) => void;
  /** 编辑角色时的回调 */
  onEditRole?: (role: Role) => void;
  /** 删除角色时的回调 */
  onDeleteRole?: (role: Role) => void;
  /** 创建角色时的回调 */
  onCreateRole?: () => void;
  /** 查看角色用户时的回调 */
  onViewRoleUsers?: (role: Role) => void;
}

/** 角色状态显示配置 */
const STATUS_CONFIG: Record<RoleStatus, { type: 'success' | 'warning' | 'error'; label: string }> = {
  active: { type: 'success', label: '启用' },
  inactive: { type: 'warning', label: '禁用' },
};

/** 角色类型显示配置 */
const TYPE_LABELS: Record<RoleType, string> = {
  system: '系统内置',
  custom: '自定义',
};

export default function RoleList({
  onSelectRole,
  onEditRole,
  onDeleteRole,
  onCreateRole,
  onViewRoleUsers,
}: RoleListProps) {
  // 列表数据状态
  const [roles, setRoles] = useState<Role[]>([]);
  const [loading, setLoading] = useState(false);
  const [totalCount, setTotalCount] = useState(0);

  // 分页和筛选状态
  const [currentPage, setCurrentPage] = useState(1);
  const [pageSize] = useState(10);
  const [filterText, setFilterText] = useState('');

  // 选中状态
  const [selectedItems, setSelectedItems] = useState<Role[]>([]);

  /**
   * 加载角色列表
   */
  const loadRoles = useCallback(async () => {
    setLoading(true);
    try {
      const params: RoleListParams = {
        page: currentPage,
        pageSize,
        keyword: filterText || undefined,
      };
      const response = await permissionService.listRoles(params);
      setRoles(response.items);
      setTotalCount(response.total);
    } catch (error) {
      console.error('加载角色列表失败:', error);
    } finally {
      setLoading(false);
    }
  }, [currentPage, pageSize, filterText]);

  useEffect(() => {
    loadRoles();
  }, [loadRoles]);

  /**
   * 处理删除操作
   */
  const handleDelete = async (role: Role) => {
    if (role.type === 'system') {
      alert('系统内置角色不可删除');
      return;
    }
    onDeleteRole?.(role);
  };

  /**
   * 处理批量删除
   */
  const handleBatchDelete = async () => {
    const customRoles = selectedItems.filter((r) => r.type === 'custom');
    if (customRoles.length === 0) {
      alert('没有可删除的自定义角色');
      return;
    }
    // 批量删除逻辑由父组件处理
    customRoles.forEach((role) => onDeleteRole?.(role));
  };

  /**
   * 处理复制角色
   */
  const handleDuplicate = async (role: Role) => {
    try {
      const newName = `${role.name} (副本)`;
      await permissionService.duplicateRole(role.id, newName);
      loadRoles();
    } catch (error) {
      console.error('复制角色失败:', error);
    }
  };

  // 表格列定义
  const columnDefinitions: TableProps<Role>['columnDefinitions'] = [
    {
      id: 'name',
      header: '角色名称',
      cell: (item) => (
        <Box>
          <Box fontWeight="bold">{item.name}</Box>
          {item.description && (
            <Box color="text-body-secondary" fontSize="body-s">
              {item.description}
            </Box>
          )}
        </Box>
      ),
      sortingField: 'name',
      width: 250,
    },
    {
      id: 'type',
      header: '类型',
      cell: (item) => (
        <Badge color={item.type === 'system' ? 'blue' : 'grey'}>
          {TYPE_LABELS[item.type]}
        </Badge>
      ),
      width: 100,
    },
    {
      id: 'status',
      header: '状态',
      cell: (item) => {
        const config = STATUS_CONFIG[item.status];
        return <StatusIndicator type={config.type}>{config.label}</StatusIndicator>;
      },
      width: 100,
    },
    {
      id: 'userCount',
      header: '用户数',
      cell: (item) => item.userCount ?? '-',
      width: 80,
    },
    {
      id: 'updatedAt',
      header: '更新时间',
      cell: (item) => new Date(item.updatedAt).toLocaleString('zh-CN'),
      sortingField: 'updatedAt',
      width: 180,
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xs">
          <Button
            variant="link"
            onClick={() => onViewRoleUsers?.(item)}
          >
            用户
          </Button>
          <ButtonDropdown
            items={[
              { id: 'edit', text: '编辑', disabled: item.type === 'system' },
              { id: 'duplicate', text: '复制' },
              { id: 'delete', text: '删除', disabled: item.type === 'system' },
            ]}
            variant="inline-icon"
            onItemClick={({ detail }) => {
              switch (detail.id) {
                case 'edit':
                  onEditRole?.(item);
                  break;
                case 'duplicate':
                  handleDuplicate(item);
                  break;
                case 'delete':
                  handleDelete(item);
                  break;
              }
            }}
          />
        </SpaceBetween>
      ),
      width: 120,
    },
  ];

  return (
    <Table
      header={
        <Header
          variant="h2"
          counter={`(${totalCount})`}
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              {selectedItems.length > 0 && (
                <Button onClick={handleBatchDelete} disabled={loading}>
                  批量删除
                </Button>
              )}
              <Button variant="primary" onClick={onCreateRole}>
                创建角色
              </Button>
            </SpaceBetween>
          }
        >
          角色管理
        </Header>
      }
      columnDefinitions={columnDefinitions}
      items={roles}
      loading={loading}
      loadingText="加载中..."
      selectionType="multi"
      selectedItems={selectedItems}
      onSelectionChange={({ detail }) => setSelectedItems(detail.selectedItems)}
      onRowClick={({ detail }) => onSelectRole?.(detail.item)}
      trackBy="id"
      empty={
        <Box textAlign="center" color="inherit">
          <b>暂无角色</b>
          <Box padding={{ bottom: 's' }} variant="p" color="inherit">
            点击"创建角色"按钮添加新角色
          </Box>
        </Box>
      }
      filter={
        <TextFilter
          filteringPlaceholder="搜索角色..."
          filteringText={filterText}
          onChange={({ detail }) => setFilterText(detail.filteringText)}
        />
      }
      pagination={
        <Pagination
          currentPageIndex={currentPage}
          pagesCount={Math.ceil(totalCount / pageSize)}
          onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
        />
      }
      preferences={
        <Button iconName="settings" variant="icon" ariaLabel="表格设置" />
      }
    />
  );
}
