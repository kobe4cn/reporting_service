/**
 * 数据源组件统一导出
 */

// 数据源类型选择器
export { default as DataSourceTypeSelector } from './DataSourceTypeSelector';
export type { DataSourceTypeSelectorProps } from './DataSourceTypeSelector';

// 数据源连接器表单
export { default as DataSourceConnectorForm } from './DataSourceConnectorForm';
export type { DataSourceConnectorFormProps } from './DataSourceConnectorForm';
export {
  createDefaultDatabaseConfig,
  createDefaultWarehouseConfig,
  createDefaultFileConfig,
  createDefaultApiConfig,
  createDefaultStreamConfig,
  getSourceCategory,
} from './DataSourceConnectorForm';

// Schema 浏览器
export { default as SchemaBrowser } from './SchemaBrowser';
export type { SchemaBrowserProps } from './SchemaBrowser';

// 数据预览组件
export { DataPreview } from './DataPreview';
export type {
  DataPreviewProps,
  ColumnInfo,
  ColumnStatistics,
  PreviewRequest,
  PreviewResponse,
} from './DataPreview';

// REST 连接器配置向导
export { default as RestConnectorWizard } from './RestConnectorWizard';
export type {
  RestConnectorWizardProps,
  RestConnectorConfig,
  EndpointConfig,
  RestAuthConfig,
  PaginationConfig,
  FieldMapping,
  RestAuthType,
  PaginationType,
} from './RestConnectorWizard';
