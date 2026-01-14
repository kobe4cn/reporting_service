/**
 * 仪表板编辑器主组件
 * 集成拖拽画布、Widget 调色板、配置面板
 */

import React, { useState, useCallback, useMemo } from 'react';
import {
  DndContext,
  DragOverlay,
  closestCenter,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
  type DragStartEvent,
  type DragEndEvent,
} from '@dnd-kit/core';
import {
  Button,
  SpaceBetween,
  Toggle,
  Box,
  ButtonDropdown,
  Icon,
  Badge,
  Popover,
  SideNavigation,
  Modal,
  FormField,
  Input,
  Select,
  Alert,
} from '@cloudscape-design/components';
import type { Dashboard, WidgetLayout, Size, WidgetType, Position } from '@/types';
import { createDefaultWidget } from '@/types/widget';
import { useDashboardStore, useUIStore } from '@/stores';
import { DashboardCanvas } from './DashboardCanvas';
import { type GridConfig, findAvailablePosition } from './gridUtils';
import { WidgetPalette } from '../palette';
import { Widget, WidgetConfigPanel } from '../widget';
import { DashboardFilters } from '../filter';
import { getDefaultSize } from '../palette/widgetDefinitions';
import {
  ShareDialog,
  CommentThread,
  NotificationBadge,
  ActivityFeed,
  useCollaborationOptional,
} from '@/components/collaboration';
import { collaborationService } from '@/services/collaboration.service';
import type { Comment, CommentThread as CommentThreadType, ShareSettings } from '@/services/collaboration.service';
import { reportService } from '@/services/report.service';
import type { ExportFormat } from '@/types';

export interface DashboardEditorProps {
  dashboard: Dashboard;
  onSave?: (dashboard: Dashboard) => void;
  onPreview?: () => void;
  onClose?: () => void;
}

// 默认网格配置
const DEFAULT_GRID_CONFIG: GridConfig = {
  columns: 12,
  rowHeight: 60,
  gap: 16,
  containerWidth: 1200,
  margin: [16, 16],
  containerPadding: [16, 16],
};

/**
 * 仪表板编辑器主组件
 */
export const DashboardEditor: React.FC<DashboardEditorProps> = ({
  dashboard,
  onSave,
  onPreview,
  onClose,
}) => {
  const { resolvedTheme } = useUIStore();
  const {
    dashboard: storeDashboard,
    selection,
    addWidget: storeAddWidget,
    updateWidget,
    removeWidget,
    duplicateWidget,
    selectWidget,
    clearSelection,
    undo,
    redo,
    canUndo,
    canRedo,
  } = useDashboardStore();

  // 从 store 或 props 获取 widgets
  const widgets = storeDashboard?.layout.widgets ?? dashboard.layout.widgets;

  // 本地状态
  const [showGrid, setShowGrid] = useState(true);
  const [zoom, setZoom] = useState(1);
  const [configWidgetId, setConfigWidgetId] = useState<string | null>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [activeId, setActiveId] = useState<string | null>(null);

  // 协作功能状态
  const [showShareDialog, setShowShareDialog] = useState(false);
  const [showCommentPanel, setShowCommentPanel] = useState(false);
  const [showActivityPanel, setShowActivityPanel] = useState(false);
  const collaboration = useCollaborationOptional();

  // 导出报表状态
  const [showExportDialog, setShowExportDialog] = useState(false);
  const [exportFormat, setExportFormat] = useState<ExportFormat>('pdf');
  const [exportReportName, setExportReportName] = useState('');
  const [exporting, setExporting] = useState(false);
  const [exportError, setExportError] = useState<string | null>(null);

  // dnd-kit 传感器
  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: {
        distance: 8,
      },
    }),
    useSensor(KeyboardSensor)
  );

  // 计算网格配置
  const gridConfig = useMemo(() => ({
    ...DEFAULT_GRID_CONFIG,
    // 可以根据容器宽度动态调整
  }), []);

  // 处理拖拽开始
  const handleDragStart = useCallback((event: DragStartEvent) => {
    setIsDragging(true);
    setActiveId(String(event.active.id));
  }, []);

  // 处理拖拽结束
  const handleDragEnd = useCallback(
    (event: DragEndEvent) => {
      setIsDragging(false);
      setActiveId(null);

      const { active, over } = event;

      if (!over) return;

      // 从调色板拖拽新 Widget
      if (String(active.id).startsWith('palette-')) {
        const data = active.data.current;
        if (data?.type === 'palette-item') {
          const widgetType = data.widgetType as WidgetType;
          const defaultSize = data.defaultSize || getDefaultSize(widgetType);

          // 查找可用位置
          const position = findAvailablePosition(defaultSize, widgets, gridConfig);

          // 添加新 Widget
          const newWidget = createDefaultWidget(widgetType, position, defaultSize);
          storeAddWidget(newWidget);
        }
      }
      // 画布内 Widget 移动
      else {
        const widgetId = String(active.id);
        const widget = widgets.find((w) => w.id === widgetId);

        if (widget && over.id === 'dashboard-canvas') {
          // 计算新位置（基于拖拽偏移）
          const delta = event.delta;
          const cellSize = gridConfig.rowHeight + (gridConfig.gap ?? 0);
          const newX = Math.max(0, widget.position.x + Math.round(delta.x / cellSize));
          const newY = Math.max(0, widget.position.y + Math.round(delta.y / cellSize));

          updateWidget(widgetId, {
            position: {
              x: Math.min(newX, gridConfig.columns - widget.size.width),
              y: newY,
            },
          });
        }
      }
    },
    [widgets, gridConfig, storeAddWidget, updateWidget]
  );

  // 处理 Widget 选择
  const handleWidgetSelect = useCallback(
    (widgetId: string, multiSelect?: boolean) => {
      selectWidget(widgetId, multiSelect);
    },
    [selectWidget]
  );

  // 处理 Widget 配置
  const handleWidgetConfigure = useCallback((widgetId: string) => {
    setConfigWidgetId(widgetId);
  }, []);

  // 处理 Widget 删除
  const handleWidgetDelete = useCallback(
    (widgetId: string) => {
      removeWidget(widgetId);
    },
    [removeWidget]
  );

  // 处理 Widget 复制
  const handleWidgetDuplicate = useCallback(
    (widgetId: string) => {
      duplicateWidget(widgetId);
    },
    [duplicateWidget]
  );

  // 处理 Widget 缩放
  const handleWidgetResize = useCallback(
    (widgetId: string, size: Size) => {
      updateWidget(widgetId, { size });
    },
    [updateWidget]
  );

  // 处理保存
  const handleSave = useCallback(() => {
    const updatedDashboard: Dashboard = {
      ...dashboard,
      layout: {
        ...dashboard.layout,
        widgets,
      },
      updatedAt: new Date().toISOString(),
    };
    onSave?.(updatedDashboard);
  }, [dashboard, widgets, onSave]);

  // 处理导出报表
  const handleExport = useCallback(async () => {
    if (!dashboard.id) {
      setExportError('请先保存仪表板');
      return;
    }

    setExporting(true);
    setExportError(null);

    try {
      // 创建报表（如果提供了报表名称）
      if (exportReportName.trim()) {
        await reportService.create({
          name: exportReportName,
          description: `基于仪表板 "${dashboard.name}" 创建的报表`,
          reportType: 'dashboard_snapshot',
          dashboardId: dashboard.id,
          config: {
            format: exportFormat,
            includedWidgets: widgets.map(w => w.id),
          },
        });
        setShowExportDialog(false);
        setExportReportName('');
      } else {
        // 直接导出（不创建报表记录）
        const blob = await reportService.exportDashboard(dashboard.id, exportFormat, {
          includedWidgets: widgets.map(w => w.id),
        });
        // 触发浏览器下载
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `${dashboard.name}.${exportFormat}`;
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
        URL.revokeObjectURL(url);
        setShowExportDialog(false);
      }
    } catch (err: any) {
      console.error('导出失败:', err);
      setExportError(err.message || '导出失败');
    } finally {
      setExporting(false);
    }
  }, [dashboard, exportFormat, exportReportName, widgets]);

  // 渲染 Widget 内容
  const renderWidget = useCallback(
    (widget: WidgetLayout) => {
      const gap = gridConfig.gap ?? 0;
      const pixelSize = {
        width:
          widget.size.width * gridConfig.rowHeight +
          (widget.size.width - 1) * gap,
        height:
          widget.size.height * gridConfig.rowHeight +
          (widget.size.height - 1) * gap,
      };

      return (
        <Widget
          widget={widget}
          width={pixelSize.width}
          height={pixelSize.height}
          isEditing={true}
          isSelected={selection.widgetIds.includes(widget.id)}
          onConfigure={() => handleWidgetConfigure(widget.id)}
          onDelete={() => handleWidgetDelete(widget.id)}
          onDuplicate={() => handleWidgetDuplicate(widget.id)}
        />
      );
    },
    [gridConfig, selection, handleWidgetConfigure, handleWidgetDelete, handleWidgetDuplicate]
  );

  // 获取正在配置的 Widget
  const configWidget = configWidgetId
    ? widgets.find((w) => w.id === configWidgetId)
    : null;

  return (
    <DndContext
      sensors={sensors}
      collisionDetection={closestCenter}
      onDragStart={handleDragStart}
      onDragEnd={handleDragEnd}
    >
      <div
        style={{
          display: 'flex',
          height: '100%',
          backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#f9fafb',
        }}
      >
        {/* 左侧调色板 */}
        <div
          style={{
            width: 280,
            borderRight: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
            overflow: 'hidden',
          }}
        >
          <WidgetPalette
            onWidgetClick={(definition) => {
              // 点击添加到画布
              const position = findAvailablePosition(
                definition.defaultSize,
                widgets,
                gridConfig
              );
              const newWidget = createDefaultWidget(
                definition.type,
                position,
                definition.defaultSize
              );
              storeAddWidget(newWidget);
            }}
          />
        </div>

        {/* 中间画布区域 */}
        <div style={{ flex: 1, display: 'flex', flexDirection: 'column' }}>
          {/* 工具栏 */}
          <div
            style={{
              padding: '8px 16px',
              borderBottom: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#ffffff',
            }}
          >
            <SpaceBetween direction="horizontal" size="s">
              <Box fontSize="heading-m" fontWeight="bold">
                {dashboard.name}
              </Box>
            </SpaceBetween>

            <SpaceBetween direction="horizontal" size="s">
              {/* 撤销/重做 */}
              <Button
                variant="icon"
                iconName="undo"
                onClick={undo}
                disabled={!canUndo()}
                ariaLabel="撤销"
              />
              <Button
                variant="icon"
                iconName="redo"
                onClick={redo}
                disabled={!canRedo()}
                ariaLabel="重做"
              />

              {/* 显示网格 */}
              <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                <Box fontSize="body-s">网格</Box>
                <Toggle checked={showGrid} onChange={(e) => setShowGrid(e.detail.checked)} />
              </div>

              {/* 缩放 */}
              <ButtonDropdown
                items={[
                  { id: '50', text: '50%' },
                  { id: '75', text: '75%' },
                  { id: '100', text: '100%' },
                  { id: '125', text: '125%' },
                  { id: '150', text: '150%' },
                ]}
                onItemClick={(e) => setZoom(parseInt(e.detail.id) / 100)}
              >
                {Math.round(zoom * 100)}%
              </ButtonDropdown>

              {/* 分隔符 */}
              <div
                style={{
                  width: 1,
                  height: 24,
                  backgroundColor: resolvedTheme === 'dark' ? '#354150' : '#e9ebed',
                }}
              />

              {/* 评论按钮 */}
              <Button
                variant="icon"
                iconName="contact"
                onClick={() => setShowCommentPanel(!showCommentPanel)}
                ariaLabel="评论"
              />

              {/* 活动日志按钮 */}
              <Button
                variant="icon"
                iconName="status-info"
                onClick={() => setShowActivityPanel(!showActivityPanel)}
                ariaLabel="活动日志"
              />

              {/* 通知图标 */}
              <NotificationBadge
                count={collaboration?.unreadCount ?? 0}
                onClick={() => {
                  // 可以打开通知中心或导航到通知页面
                }}
              />

              {/* 分享按钮 */}
              <Button
                iconName="share"
                onClick={() => setShowShareDialog(true)}
              >
                分享
              </Button>

              {/* 预览 */}
              <Button onClick={onPreview}>预览</Button>

              {/* 导出报表 */}
              <ButtonDropdown
                items={[
                  { id: 'export-pdf', text: '导出 PDF' },
                  { id: 'export-excel', text: '导出 Excel' },
                  { id: 'export-html', text: '导出 HTML' },
                  { id: 'divider', text: '-' },
                  { id: 'create-report', text: '创建报表...' },
                ]}
                onItemClick={(e) => {
                  if (e.detail.id === 'create-report') {
                    setExportReportName(`${dashboard.name} - 报表`);
                    setShowExportDialog(true);
                  } else {
                    const format = e.detail.id.replace('export-', '') as ExportFormat;
                    setExportFormat(format);
                    handleExport();
                  }
                }}
              >
                导出
              </ButtonDropdown>

              {/* 保存 */}
              <Button variant="primary" onClick={handleSave}>
                保存
              </Button>
            </SpaceBetween>
          </div>

          {/* 筛选器栏 */}
          {dashboard.filters?.filters && dashboard.filters.filters.length > 0 && (
            <DashboardFilters filters={dashboard.filters.filters.map((f) => ({
              id: f.id,
              field: f.fieldId,
              label: f.name,
              type: f.filterType === 'multi_select' ? 'multiselect'
                : f.filterType === 'date_range' ? 'dateRange'
                : f.filterType === 'dropdown' ? 'select'
                : 'search',
              placeholder: undefined,
            }))} />
          )}

          {/* 画布 */}
          <div
            style={{
              flex: 1,
              overflow: 'auto',
              padding: 16,
            }}
          >
            <DashboardCanvas
              widgets={widgets}
              gridConfig={gridConfig}
              isEditing={true}
              showGrid={showGrid}
              zoom={zoom}
              onWidgetSelect={handleWidgetSelect}
              onWidgetConfigure={handleWidgetConfigure}
              onWidgetDelete={handleWidgetDelete}
              onWidgetDuplicate={handleWidgetDuplicate}
              onWidgetResize={handleWidgetResize}
              renderWidget={renderWidget}
            />
          </div>
        </div>

        {/* 右侧配置面板 */}
        {configWidget && (
          <div
            style={{
              width: 320,
              borderLeft: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
              overflow: 'hidden',
            }}
          >
            <WidgetConfigPanel
              widget={configWidget}
              onClose={() => setConfigWidgetId(null)}
            />
          </div>
        )}
      </div>

      {/* 拖拽预览 */}
      <DragOverlay>
        {activeId && isDragging && (
          <div
            style={{
              padding: '8px 16px',
              backgroundColor: resolvedTheme === 'dark' ? '#192534' : '#ffffff',
              border: `2px dashed ${resolvedTheme === 'dark' ? '#539fe5' : '#0972d3'}`,
              borderRadius: 8,
              opacity: 0.8,
            }}
          >
            拖拽中...
          </div>
        )}
      </DragOverlay>

      {/* 分享对话框 */}
      {showShareDialog && dashboard.id && (
        <ShareDialog
          visible={showShareDialog}
          onDismiss={() => setShowShareDialog(false)}
          resourceType="dashboard"
          resourceId={dashboard.id}
          resourceName={dashboard.name}
          onLoadShareSettings={async () => {
            return await collaborationService.getShareSettings('dashboard', dashboard.id);
          }}
          onSearchTargets={async (query) => {
            return await collaborationService.searchShareableTargets(query);
          }}
          onCreateShare={async (data) => {
            return await collaborationService.createShare(data);
          }}
          onUpdateShare={async (shareId, permission) => {
            return await collaborationService.updateShare(shareId, permission);
          }}
          onDeleteShare={async (shareId) => {
            await collaborationService.deleteShare(shareId);
          }}
          onCreateShareLink={async (data) => {
            return await collaborationService.createShareLink(data);
          }}
          onUpdateShareLink={async (linkId, data) => {
            return await collaborationService.updateShareLink(linkId, data);
          }}
          onDisableShareLink={async (linkId) => {
            await collaborationService.disableShareLink(linkId);
          }}
        />
      )}

      {/* 评论侧边面板 */}
      {showCommentPanel && (
        <div
          style={{
            position: 'fixed',
            top: 0,
            right: 0,
            width: 360,
            height: '100vh',
            backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#ffffff',
            borderLeft: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
            zIndex: 1000,
            display: 'flex',
            flexDirection: 'column',
            boxShadow: '-4px 0 8px rgba(0, 0, 0, 0.1)',
          }}
        >
          <div
            style={{
              padding: '12px 16px',
              borderBottom: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
              display: 'flex',
              justifyContent: 'space-between',
              alignItems: 'center',
            }}
          >
            <Box fontSize="heading-s" fontWeight="bold">
              评论
            </Box>
            <Button
              variant="icon"
              iconName="close"
              onClick={() => setShowCommentPanel(false)}
              ariaLabel="关闭评论面板"
            />
          </div>
          <div style={{ flex: 1, overflow: 'auto', padding: 16 }}>
            <Box color="text-body-secondary" textAlign="center" padding="l">
              暂无评论
            </Box>
          </div>
        </div>
      )}

      {/* 活动日志侧边面板 */}
      {showActivityPanel && (
        <div
          style={{
            position: 'fixed',
            top: 0,
            right: showCommentPanel ? 360 : 0,
            width: 360,
            height: '100vh',
            backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#ffffff',
            borderLeft: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
            zIndex: 1000,
            display: 'flex',
            flexDirection: 'column',
            boxShadow: '-4px 0 8px rgba(0, 0, 0, 0.1)',
          }}
        >
          <div
            style={{
              padding: '12px 16px',
              borderBottom: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
              display: 'flex',
              justifyContent: 'space-between',
              alignItems: 'center',
            }}
          >
            <Box fontSize="heading-s" fontWeight="bold">
              活动日志
            </Box>
            <Button
              variant="icon"
              iconName="close"
              onClick={() => setShowActivityPanel(false)}
              ariaLabel="关闭活动日志面板"
            />
          </div>
          <div style={{ flex: 1, overflow: 'auto', padding: 16 }}>
            <Box color="text-body-secondary" textAlign="center" padding="l">
              暂无活动记录
            </Box>
          </div>
        </div>
      )}

      {/* 导出报表对话框 */}
      <Modal
        visible={showExportDialog}
        onDismiss={() => setShowExportDialog(false)}
        header="创建报表"
        size="medium"
        footer={
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={() => setShowExportDialog(false)}>取消</Button>
            <Button
              variant="primary"
              onClick={handleExport}
              loading={exporting}
            >
              创建
            </Button>
          </SpaceBetween>
        }
      >
        <SpaceBetween size="l">
          {exportError && (
            <Alert type="error" dismissible onDismiss={() => setExportError(null)}>
              {exportError}
            </Alert>
          )}

          <FormField
            label="报表名称"
            description="为报表指定一个名称，方便后续查找和管理"
          >
            <Input
              value={exportReportName}
              onChange={(e) => setExportReportName(e.detail.value)}
              placeholder="例如：每月销售报表"
            />
          </FormField>

          <FormField
            label="导出格式"
            description="选择报表的输出格式"
          >
            <Select
              selectedOption={{
                label: exportFormat === 'pdf' ? 'PDF' : exportFormat === 'excel' ? 'Excel' : 'HTML',
                value: exportFormat,
              }}
              onChange={(e) => setExportFormat(e.detail.selectedOption?.value as ExportFormat || 'pdf')}
              options={[
                { label: 'PDF', value: 'pdf', description: '适合打印和分享' },
                { label: 'Excel', value: 'excel', description: '适合数据分析' },
                { label: 'HTML', value: 'html', description: '适合网页展示' },
              ]}
            />
          </FormField>

          <Box color="text-body-secondary" fontSize="body-s">
            报表将基于当前仪表板 "{dashboard.name}" 的快照创建，
            创建后可在报表列表中查看和管理。
          </Box>
        </SpaceBetween>
      </Modal>
    </DndContext>
  );
};

export default DashboardEditor;
