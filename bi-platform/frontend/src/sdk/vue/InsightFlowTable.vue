<!--
  InsightFlow Table Vue 组件 (存根)
  TODO: 实现完整的 Vue 3 组件
-->
<template>
  <div class="insightflow-table">
    <slot>Table placeholder</slot>
  </div>
</template>

<script lang="ts">
import { defineComponent } from 'vue';

export default defineComponent({
  name: 'InsightFlowTable',
  props: {
    token: { type: String, required: true },
    tableId: { type: String, default: '' },
    widgetId: { type: String, default: '' },
    datasetId: { type: String, default: '' },
    theme: { type: Object, default: null },
    height: { type: [String, Number], default: 400 },
    allowSort: { type: Boolean, default: true },
    allowFilter: { type: Boolean, default: true },
    allowExport: { type: Boolean, default: true },
  },
  emits: ['load', 'error', 'interact'],
});
</script>
