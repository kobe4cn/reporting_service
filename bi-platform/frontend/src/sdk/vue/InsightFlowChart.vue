<!--
  InsightFlow Chart Vue 组件 (存根)
  TODO: 实现完整的 Vue 3 组件
-->
<template>
  <div class="insightflow-chart">
    <slot>Chart placeholder</slot>
  </div>
</template>

<script lang="ts">
import { defineComponent } from 'vue';

export default defineComponent({
  name: 'InsightFlowChart',
  props: {
    token: { type: String, required: true },
    chartId: { type: String, default: '' },
    widgetId: { type: String, default: '' },
    datasetId: { type: String, default: '' },
    theme: { type: Object, default: null },
    height: { type: [String, Number], default: 400 },
    width: { type: [String, Number], default: '100%' },
    showToolbar: { type: Boolean, default: true },
  },
  emits: ['load', 'error', 'interact'],
});
</script>
