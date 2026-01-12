/**
 * InsightFlow SDK Vite 构建配置
 * 用于构建独立的 SDK 包，支持 ESM、CJS 和 UMD 格式
 */

import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import vue from '@vitejs/plugin-vue';
import path from 'path';
import { resolve } from 'path';

export default defineConfig({
  plugins: [
    react(),
    vue(),
  ],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
      '@components': path.resolve(__dirname, './src/components'),
      '@types': path.resolve(__dirname, './src/types'),
    },
  },
  build: {
    outDir: 'dist/sdk',
    sourcemap: true,
    lib: {
      entry: {
        // 主入口
        index: resolve(__dirname, 'src/sdk/index.ts'),
        // React 组件入口
        react: resolve(__dirname, 'src/sdk/react/index.ts'),
        // Vue 组件入口
        vue: resolve(__dirname, 'src/sdk/vue/index.ts'),
        // Vanilla JS 入口
        vanilla: resolve(__dirname, 'src/sdk/vanilla/index.ts'),
        // UMD 入口
        umd: resolve(__dirname, 'src/sdk/umd.ts'),
      },
      name: 'InsightFlow',
      formats: ['es', 'cjs', 'umd'],
      fileName: (format, entryName) => {
        if (format === 'umd') {
          return `insightflow-sdk.umd.js`;
        }
        if (format === 'cjs') {
          return `${entryName}.cjs`;
        }
        return `${entryName}.js`;
      },
    },
    rollupOptions: {
      // 外部化依赖，不打包到 SDK 中
      external: [
        'react',
        'react-dom',
        'vue',
        'echarts',
        'echarts-for-react',
        // Cloudscape 组件在 SDK 中不使用，仅在主应用中使用
        '@cloudscape-design/components',
        '@cloudscape-design/design-tokens',
        '@cloudscape-design/global-styles',
      ],
      output: {
        // 为外部依赖提供全局变量名称（UMD 构建）
        globals: {
          react: 'React',
          'react-dom': 'ReactDOM',
          vue: 'Vue',
          echarts: 'echarts',
          'echarts-for-react': 'ReactECharts',
        },
        // 确保 CSS 被提取
        assetFileNames: (assetInfo) => {
          if (assetInfo.name?.endsWith('.css')) {
            return 'insightflow-sdk.css';
          }
          return assetInfo.name ?? 'assets/[name][extname]';
        },
      },
    },
    // 最小化配置
    minify: 'terser',
    terserOptions: {
      compress: {
        drop_console: true,
        drop_debugger: true,
      },
    },
  },
  // 定义环境变量
  define: {
    'process.env.NODE_ENV': JSON.stringify('production'),
  },
});
