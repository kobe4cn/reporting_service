import { DefineComponent } from 'vue';

declare const InsightFlowChart: DefineComponent<{
  token: string;
  chartId?: string;
  widgetId?: string;
  datasetId?: string;
  theme?: object;
  height?: string | number;
  width?: string | number;
  showToolbar?: boolean;
}, {}, any>;

export default InsightFlowChart;
