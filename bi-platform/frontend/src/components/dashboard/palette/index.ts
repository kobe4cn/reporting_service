/**
 * Widget 调色板组件导出
 */

export { WidgetPalette } from './WidgetPalette';
export type { WidgetPaletteProps } from './WidgetPalette';

export { WidgetPaletteItem } from './WidgetPaletteItem';
export type { WidgetPaletteItemProps } from './WidgetPaletteItem';

export {
  WIDGET_DEFINITIONS,
  WIDGET_CATEGORIES,
  getWidgetsByCategory,
  getWidgetDefinition,
  getDefaultSize,
} from './widgetDefinitions';
export type { WidgetDefinition, WidgetCategory } from './widgetDefinitions';
