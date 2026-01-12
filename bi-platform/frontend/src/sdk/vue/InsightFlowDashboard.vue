<!--
  InsightFlow Dashboard Vue 组件 (存根)
  TODO: 实现完整的 Vue 3 组件
-->
<template>
  <div class="insightflow-dashboard">
    <slot>Dashboard placeholder</slot>
  </div>
</template>

<script lang="ts">
import { defineComponent } from 'vue';

export default defineComponent({
  name: 'InsightFlowDashboard',
  props: {
    token: { type: String, required: true },
    dashboardId: { type: String, required: true },
    theme: { type: Object, default: null },
    height: { type: [String, Number], default: '100%' },
    width: { type: [String, Number], default: '100%' },
  },
  emits: ['load', 'error', 'interact'],
});
</script>
