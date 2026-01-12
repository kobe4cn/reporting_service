/**
 * InsightFlow SDK Vue 导出
 */

// 组件
export { default as InsightFlowDashboard } from './InsightFlowDashboard.vue';
export { default as InsightFlowChart } from './InsightFlowChart.vue';
export { default as InsightFlowTable } from './InsightFlowTable.vue';

// Vue 插件安装
import type { App } from 'vue';
import InsightFlowDashboard from './InsightFlowDashboard.vue';
import InsightFlowChart from './InsightFlowChart.vue';
import InsightFlowTable from './InsightFlowTable.vue';

export interface InsightFlowVuePluginOptions {
  /** 组件名称前缀 */
  prefix?: string;
}

/**
 * Vue 插件安装函数
 */
export function install(app: App, options: InsightFlowVuePluginOptions = {}): void {
  const prefix = options.prefix ?? 'InsightFlow';

  app.component(`${prefix}Dashboard`, InsightFlowDashboard);
  app.component(`${prefix}Chart`, InsightFlowChart);
  app.component(`${prefix}Table`, InsightFlowTable);
}

export default {
  install,
};
