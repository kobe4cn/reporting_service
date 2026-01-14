/**
 * 报表导出面板组件
 * 提供多格式导出功能和进度跟踪
 */

import React, { useState, useCallback, useEffect } from 'react';
import {
  Box,
  Button,
  SpaceBetween,
  Modal,
  FormField,
  Select,
  Input,
  Checkbox,
  ProgressBar,
  StatusIndicator,
  Alert,
  ColumnLayout,
  Container,
  Header,
  Badge,
  Popover,
  Icon,
  Tiles,
} from '@cloudscape-design/components';

// 导出格式类型
export type ExportFormat = 'pdf' | 'excel' | 'csv' | 'pptx' | 'png' | 'svg';

// 导出任务状态
export type ExportStatus = 'pending' | 'processing' | 'completed' | 'failed' | 'cancelled';

// 导出任务
export interface ExportTask {
  id: string;
  name: string;
  format: ExportFormat;
  status: ExportStatus;
  progress: number;
  createdAt: string;
  completedAt?: string;
  downloadUrl?: string;
  fileSize?: number;
  errorMessage?: string;
}

// 导出选项
export interface ExportOptions {
  format: ExportFormat;
  filename?: string;
  /** PDF/PPTX 选项 */
  pageSize?: 'A4' | 'A3' | 'Letter' | 'Legal';
  orientation?: 'portrait' | 'landscape';
  includeFilters?: boolean;
  includeTimestamp?: boolean;
  /** Excel 选项 */
  sheetName?: string;
  includeHeaders?: boolean;
  /** CSV 选项 */
  delimiter?: ',' | ';' | '\t';
  encoding?: 'utf-8' | 'gbk' | 'utf-16';
  /** 图片选项 */
  resolution?: 'standard' | 'high' | 'print';
  backgroundColor?: string;
}

export interface ExportPanelProps {
  /** 支持的导出格式 */
  supportedFormats?: ExportFormat[];
  /** 默认文件名 */
  defaultFilename?: string;
  /** 触发导出 */
  onExport: (options: ExportOptions) => Promise<ExportTask>;
  /** 取消导出 */
  onCancel?: (taskId: string) => void;
  /** 下载文件 */
  onDownload?: (task: ExportTask) => void;
  /** 当前导出任务列表 */
  tasks?: ExportTask[];
  /** 是否显示历史记录 */
  showHistory?: boolean;
  /** 紧凑模式 */
  compact?: boolean;
}

// 格式配置
const FORMAT_CONFIG: Record<ExportFormat, {
  label: string;
  icon: string;
  description: string;
  color: 'blue' | 'green' | 'red' | 'grey';
}> = {
  pdf: { label: 'PDF', icon: '📄', description: '便于打印和分享', color: 'red' },
  excel: { label: 'Excel', icon: '📊', description: '支持公式和数据分析', color: 'green' },
  csv: { label: 'CSV', icon: '📋', description: '通用数据格式', color: 'grey' },
  pptx: { label: 'PowerPoint', icon: '📽️', description: '演示文稿格式', color: 'red' },
  png: { label: 'PNG', icon: '🖼️', description: '高清图片格式', color: 'blue' },
  svg: { label: 'SVG', icon: '🎨', description: '矢量图格式', color: 'blue' },
};

export function ExportPanel({
  supportedFormats = ['pdf', 'excel', 'csv', 'png'],
  defaultFilename = 'export',
  onExport,
  onCancel,
  onDownload,
  tasks = [],
  showHistory = true,
  compact = false,
}: ExportPanelProps) {
  const [showModal, setShowModal] = useState(false);
  const [selectedFormat, setSelectedFormat] = useState<ExportFormat>(supportedFormats[0]);
  const [filename, setFilename] = useState(defaultFilename);
  const [options, setOptions] = useState<Partial<ExportOptions>>({});
  const [exporting, setExporting] = useState(false);
  const [currentTask, setCurrentTask] = useState<ExportTask | null>(null);

  // 重置选项当格式变化时
  useEffect(() => {
    setOptions({});
  }, [selectedFormat]);

  // 开始导出
  const handleExport = useCallback(async () => {
    setExporting(true);
    try {
      const task = await onExport({
        format: selectedFormat,
        filename: filename || defaultFilename,
        ...options,
      });
      setCurrentTask(task);
    } catch (error) {
      console.error('导出失败:', error);
    } finally {
      setExporting(false);
    }
  }, [selectedFormat, filename, options, onExport, defaultFilename]);

  // 取消导出
  const handleCancel = useCallback(() => {
    if (currentTask && onCancel) {
      onCancel(currentTask.id);
      setCurrentTask(null);
    }
  }, [currentTask, onCancel]);

  // 下载完成的文件
  const handleDownload = useCallback((task: ExportTask) => {
    if (task.downloadUrl) {
      if (onDownload) {
        onDownload(task);
      } else {
        // 默认下载行为
        const link = document.createElement('a');
        link.href = task.downloadUrl;
        link.download = task.name;
        link.click();
      }
    }
  }, [onDownload]);

  // 格式化文件大小
  const formatFileSize = (bytes?: number) => {
    if (!bytes) return '-';
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  };

  // 紧凑模式 - 只显示导出按钮
  if (compact) {
    return (
      <>
        <Button onClick={() => setShowModal(true)} iconName="download">
          导出
        </Button>
        <ExportModal
          visible={showModal}
          onDismiss={() => setShowModal(false)}
          supportedFormats={supportedFormats}
          selectedFormat={selectedFormat}
          onFormatChange={setSelectedFormat}
          filename={filename}
          onFilenameChange={setFilename}
          options={options}
          onOptionsChange={setOptions}
          onExport={handleExport}
          exporting={exporting}
          currentTask={currentTask}
          onCancel={handleCancel}
          onDownload={handleDownload}
        />
      </>
    );
  }

  // 完整模式
  return (
    <Container
      header={
        <Header
          variant="h2"
          actions={
            <Button onClick={() => setShowModal(true)} iconName="download">
              新建导出
            </Button>
          }
        >
          导出管理
        </Header>
      }
    >
      <SpaceBetween size="l">
        {/* 当前进行中的任务 */}
        {currentTask && currentTask.status === 'processing' && (
          <Alert type="info" header="正在导出...">
            <SpaceBetween size="s">
              <Box>{currentTask.name}</Box>
              <ProgressBar
                value={currentTask.progress}
                label="导出进度"
                description={`${currentTask.progress}%`}
              />
              <Button onClick={handleCancel} variant="link">
                取消导出
              </Button>
            </SpaceBetween>
          </Alert>
        )}

        {/* 导出历史 */}
        {showHistory && tasks.length > 0 && (
          <ExportHistory
            tasks={tasks}
            onDownload={handleDownload}
            onCancel={onCancel}
          />
        )}

        {/* 空状态 */}
        {tasks.length === 0 && !currentTask && (
          <Box textAlign="center" color="text-body-secondary" padding="l">
            <Icon name="download" size="big" />
            <Box variant="p" padding={{ top: 's' }}>
              暂无导出记录
            </Box>
            <Button onClick={() => setShowModal(true)} variant="primary">
              开始导出
            </Button>
          </Box>
        )}
      </SpaceBetween>

      {/* 导出配置模态框 */}
      <ExportModal
        visible={showModal}
        onDismiss={() => setShowModal(false)}
        supportedFormats={supportedFormats}
        selectedFormat={selectedFormat}
        onFormatChange={setSelectedFormat}
        filename={filename}
        onFilenameChange={setFilename}
        options={options}
        onOptionsChange={setOptions}
        onExport={handleExport}
        exporting={exporting}
        currentTask={currentTask}
        onCancel={handleCancel}
        onDownload={handleDownload}
      />
    </Container>
  );
}

/**
 * 导出配置模态框
 */
interface ExportModalProps {
  visible: boolean;
  onDismiss: () => void;
  supportedFormats: ExportFormat[];
  selectedFormat: ExportFormat;
  onFormatChange: (format: ExportFormat) => void;
  filename: string;
  onFilenameChange: (name: string) => void;
  options: Partial<ExportOptions>;
  onOptionsChange: (options: Partial<ExportOptions>) => void;
  onExport: () => void;
  exporting: boolean;
  currentTask: ExportTask | null;
  onCancel: () => void;
  onDownload: (task: ExportTask) => void;
}

function ExportModal({
  visible,
  onDismiss,
  supportedFormats,
  selectedFormat,
  onFormatChange,
  filename,
  onFilenameChange,
  options,
  onOptionsChange,
  onExport,
  exporting,
  currentTask,
  onCancel,
  onDownload,
}: ExportModalProps) {
  // 正在处理或已完成显示进度
  if (currentTask && (currentTask.status === 'processing' || currentTask.status === 'completed')) {
    return (
      <Modal
        visible={visible}
        onDismiss={onDismiss}
        header="导出状态"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              {currentTask.status === 'processing' && (
                <Button onClick={onCancel}>取消</Button>
              )}
              {currentTask.status === 'completed' && (
                <Button variant="primary" onClick={() => onDownload(currentTask)}>
                  下载文件
                </Button>
              )}
              <Button onClick={onDismiss}>关闭</Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="l">
          <Box textAlign="center">
            {currentTask.status === 'processing' && (
              <StatusIndicator type="loading">正在生成文件...</StatusIndicator>
            )}
            {currentTask.status === 'completed' && (
              <StatusIndicator type="success">导出完成</StatusIndicator>
            )}
          </Box>

          <ProgressBar
            value={currentTask.progress}
            status={currentTask.status === 'completed' ? 'success' : 'in-progress'}
          />

          <ColumnLayout columns={2} variant="text-grid">
            <div>
              <Box variant="awsui-key-label">文件名</Box>
              <Box>{currentTask.name}</Box>
            </div>
            <div>
              <Box variant="awsui-key-label">格式</Box>
              <Badge color={FORMAT_CONFIG[selectedFormat].color}>
                {FORMAT_CONFIG[selectedFormat].label}
              </Badge>
            </div>
            {currentTask.fileSize && (
              <div>
                <Box variant="awsui-key-label">文件大小</Box>
                <Box>{formatFileSize(currentTask.fileSize)}</Box>
              </div>
            )}
          </ColumnLayout>
        </SpaceBetween>
      </Modal>
    );
  }

  // 配置界面
  return (
    <Modal
      visible={visible}
      onDismiss={onDismiss}
      header="导出设置"
      size="medium"
      footer={
        <Box float="right">
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={onDismiss}>取消</Button>
            <Button variant="primary" onClick={onExport} loading={exporting}>
              开始导出
            </Button>
          </SpaceBetween>
        </Box>
      }
    >
      <SpaceBetween size="l">
        {/* 格式选择 */}
        <FormField label="导出格式">
          <Tiles
            value={selectedFormat}
            onChange={({ detail }) => onFormatChange(detail.value as ExportFormat)}
            items={supportedFormats.map(format => ({
              value: format,
              label: FORMAT_CONFIG[format].label,
              description: FORMAT_CONFIG[format].description,
            }))}
          />
        </FormField>

        {/* 文件名 */}
        <FormField label="文件名">
          <Input
            value={filename}
            onChange={({ detail }) => onFilenameChange(detail.value)}
            placeholder="输入文件名"
          />
        </FormField>

        {/* 格式特定选项 */}
        <FormatOptions
          format={selectedFormat}
          options={options}
          onChange={onOptionsChange}
        />
      </SpaceBetween>
    </Modal>
  );
}

// 格式化文件大小的辅助函数
function formatFileSize(bytes?: number): string {
  if (!bytes) return '-';
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

/**
 * 格式特定选项
 */
interface FormatOptionsProps {
  format: ExportFormat;
  options: Partial<ExportOptions>;
  onChange: (options: Partial<ExportOptions>) => void;
}

function FormatOptions({ format, options, onChange }: FormatOptionsProps) {
  switch (format) {
    case 'pdf':
    case 'pptx':
      return (
        <SpaceBetween size="m">
          <FormField label="页面大小">
            <Select
              selectedOption={{ value: options.pageSize || 'A4', label: options.pageSize || 'A4' }}
              onChange={({ detail }) => onChange({ ...options, pageSize: detail.selectedOption.value as ExportOptions['pageSize'] })}
              options={[
                { value: 'A4', label: 'A4' },
                { value: 'A3', label: 'A3' },
                { value: 'Letter', label: 'Letter' },
                { value: 'Legal', label: 'Legal' },
              ]}
            />
          </FormField>
          <FormField label="方向">
            <Select
              selectedOption={{
                value: options.orientation || 'portrait',
                label: options.orientation === 'landscape' ? '横向' : '纵向'
              }}
              onChange={({ detail }) => onChange({ ...options, orientation: detail.selectedOption.value as ExportOptions['orientation'] })}
              options={[
                { value: 'portrait', label: '纵向' },
                { value: 'landscape', label: '横向' },
              ]}
            />
          </FormField>
          <Checkbox
            checked={options.includeFilters ?? true}
            onChange={({ detail }) => onChange({ ...options, includeFilters: detail.checked })}
          >
            包含筛选条件
          </Checkbox>
          <Checkbox
            checked={options.includeTimestamp ?? true}
            onChange={({ detail }) => onChange({ ...options, includeTimestamp: detail.checked })}
          >
            包含导出时间戳
          </Checkbox>
        </SpaceBetween>
      );

    case 'excel':
      return (
        <SpaceBetween size="m">
          <FormField label="工作表名称">
            <Input
              value={options.sheetName || ''}
              onChange={({ detail }) => onChange({ ...options, sheetName: detail.value })}
              placeholder="Sheet1"
            />
          </FormField>
          <Checkbox
            checked={options.includeHeaders ?? true}
            onChange={({ detail }) => onChange({ ...options, includeHeaders: detail.checked })}
          >
            包含列标题
          </Checkbox>
        </SpaceBetween>
      );

    case 'csv':
      return (
        <SpaceBetween size="m">
          <FormField label="分隔符">
            <Select
              selectedOption={{ value: options.delimiter || ',', label: options.delimiter === ';' ? '分号 (;)' : options.delimiter === '\t' ? '制表符' : '逗号 (,)' }}
              onChange={({ detail }) => onChange({ ...options, delimiter: detail.selectedOption.value as ExportOptions['delimiter'] })}
              options={[
                { value: ',', label: '逗号 (,)' },
                { value: ';', label: '分号 (;)' },
                { value: '\t', label: '制表符' },
              ]}
            />
          </FormField>
          <FormField label="编码">
            <Select
              selectedOption={{ value: options.encoding || 'utf-8', label: options.encoding?.toUpperCase() || 'UTF-8' }}
              onChange={({ detail }) => onChange({ ...options, encoding: detail.selectedOption.value as ExportOptions['encoding'] })}
              options={[
                { value: 'utf-8', label: 'UTF-8' },
                { value: 'gbk', label: 'GBK (中文)' },
                { value: 'utf-16', label: 'UTF-16' },
              ]}
            />
          </FormField>
        </SpaceBetween>
      );

    case 'png':
    case 'svg':
      return (
        <SpaceBetween size="m">
          <FormField label="分辨率">
            <Select
              selectedOption={{
                value: options.resolution || 'standard',
                label: options.resolution === 'high' ? '高清 (2x)' : options.resolution === 'print' ? '打印 (3x)' : '标准 (1x)'
              }}
              onChange={({ detail }) => onChange({ ...options, resolution: detail.selectedOption.value as ExportOptions['resolution'] })}
              options={[
                { value: 'standard', label: '标准 (1x)' },
                { value: 'high', label: '高清 (2x)' },
                { value: 'print', label: '打印 (3x)' },
              ]}
            />
          </FormField>
          <FormField label="背景色">
            <Input
              value={options.backgroundColor || '#ffffff'}
              onChange={({ detail }) => onChange({ ...options, backgroundColor: detail.value })}
              placeholder="#ffffff"
            />
          </FormField>
        </SpaceBetween>
      );

    default:
      return null;
  }
}

/**
 * 导出历史记录
 */
interface ExportHistoryProps {
  tasks: ExportTask[];
  onDownload: (task: ExportTask) => void;
  onCancel?: (taskId: string) => void;
}

function ExportHistory({ tasks, onDownload, onCancel }: ExportHistoryProps) {
  const getStatusIndicator = (status: ExportStatus) => {
    switch (status) {
      case 'pending':
        return <StatusIndicator type="pending">等待中</StatusIndicator>;
      case 'processing':
        return <StatusIndicator type="loading">处理中</StatusIndicator>;
      case 'completed':
        return <StatusIndicator type="success">完成</StatusIndicator>;
      case 'failed':
        return <StatusIndicator type="error">失败</StatusIndicator>;
      case 'cancelled':
        return <StatusIndicator type="stopped">已取消</StatusIndicator>;
      default:
        return null;
    }
  };

  return (
    <SpaceBetween size="s">
      <Box variant="h3">导出历史</Box>
      {tasks.map(task => (
        <Box
          key={task.id}
          padding="s"
          variant="div"
        >
          <SpaceBetween direction="horizontal" size="m">
            <SpaceBetween direction="horizontal" size="xs">
              <Badge color={FORMAT_CONFIG[task.format]?.color || 'grey'}>
                {FORMAT_CONFIG[task.format]?.label || task.format}
              </Badge>
              <Box>{task.name}</Box>
            </SpaceBetween>

            {getStatusIndicator(task.status)}

            {task.status === 'processing' && (
              <Box variant="small">{task.progress}%</Box>
            )}

            {task.fileSize && (
              <Box color="text-body-secondary" variant="small">
                {formatFileSize(task.fileSize)}
              </Box>
            )}

            <SpaceBetween direction="horizontal" size="xxs">
              {task.status === 'completed' && task.downloadUrl && (
                <Button variant="link" onClick={() => onDownload(task)}>
                  下载
                </Button>
              )}
              {task.status === 'processing' && onCancel && (
                <Button variant="link" onClick={() => onCancel(task.id)}>
                  取消
                </Button>
              )}
            </SpaceBetween>
          </SpaceBetween>

          {task.status === 'failed' && task.errorMessage && (
            <Box color="text-status-error" variant="small" padding={{ top: 'xxs' }}>
              {task.errorMessage}
            </Box>
          )}
        </Box>
      ))}
    </SpaceBetween>
  );
}

/**
 * 导出按钮（简化版，用于工具栏）
 */
export interface ExportButtonProps {
  onExport: (format: ExportFormat) => void;
  formats?: ExportFormat[];
  loading?: boolean;
  disabled?: boolean;
}

export function ExportButton({
  onExport,
  formats = ['pdf', 'excel', 'csv'],
  loading = false,
  disabled = false,
}: ExportButtonProps) {
  return (
    <Popover
      dismissButton={false}
      position="bottom"
      size="small"
      triggerType="custom"
      content={
        <SpaceBetween size="xxs">
          {formats.map(format => (
            <Button
              key={format}
              variant="link"
              onClick={() => onExport(format)}
            >
              {FORMAT_CONFIG[format]?.icon} {FORMAT_CONFIG[format]?.label}
            </Button>
          ))}
        </SpaceBetween>
      }
    >
      <Button iconName="download" loading={loading} disabled={disabled}>
        导出
      </Button>
    </Popover>
  );
}
