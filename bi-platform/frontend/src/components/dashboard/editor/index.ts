/**
 * 仪表板编辑器组件导出
 */

export { DashboardEditor } from './DashboardEditor';
export type { DashboardEditorProps } from './DashboardEditor';

export { DashboardCanvas } from './DashboardCanvas';
export type { DashboardCanvasProps } from './DashboardCanvas';

export { WidgetWrapper } from './WidgetWrapper';
export type { WidgetWrapperProps } from './WidgetWrapper';

export { useDashboardDnd } from './useDashboardDnd';

export {
  gridToPixel,
  pixelToGrid,
  checkCollision,
  findAvailablePosition,
  calculateCanvasHeight,
  generateGridLines,
  type GridConfig,
} from './gridUtils';
