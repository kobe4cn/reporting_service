import { DefineComponent } from 'vue';

declare const InsightFlowDashboard: DefineComponent<{
  token: string;
  dashboardId: string;
  theme?: object;
  height?: string | number;
  width?: string | number;
}, {}, any>;

export default InsightFlowDashboard;
