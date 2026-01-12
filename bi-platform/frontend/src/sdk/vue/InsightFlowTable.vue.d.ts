import { DefineComponent } from 'vue';

declare const InsightFlowTable: DefineComponent<{
  token: string;
  tableId?: string;
  widgetId?: string;
  datasetId?: string;
  theme?: object;
  height?: string | number;
  allowSort?: boolean;
  allowFilter?: boolean;
  allowExport?: boolean;
}, {}, any>;

export default InsightFlowTable;
