/**
 * InsightFlow BI 前端性能测试 - Lighthouse 配置
 *
 * 运行命令:
 * npx lhci autorun --config=lighthouse.config.js
 *
 * 或单独运行:
 * lighthouse http://localhost:5173 --config=lighthouse.config.js --output=html
 */

module.exports = {
  ci: {
    collect: {
      // 测试页面列表
      url: [
        'http://localhost:5173/',           // 首页/登录页
        'http://localhost:5173/dashboards', // 仪表板列表
        'http://localhost:5173/datasources', // 数据源列表
        'http://localhost:5173/nlq',         // NLQ 查询页面
      ],
      numberOfRuns: 3,  // 每个页面运行3次取平均
      startServerCommand: 'cd ../../frontend && npm run preview',
      startServerReadyPattern: 'Local:',
      startServerReadyTimeout: 30000,
      settings: {
        preset: 'desktop',
        // Chrome 配置
        chromeFlags: '--no-sandbox --headless --disable-gpu',
        // 仅测量性能相关指标
        onlyCategories: ['performance', 'accessibility', 'best-practices'],
      },
    },
    assert: {
      // 性能阈值断言
      assertions: {
        // Core Web Vitals
        'first-contentful-paint': ['error', { maxNumericValue: 2000 }],        // FCP < 2s
        'largest-contentful-paint': ['error', { maxNumericValue: 3000 }],      // LCP < 3s
        'cumulative-layout-shift': ['error', { maxNumericValue: 0.1 }],        // CLS < 0.1
        'total-blocking-time': ['warn', { maxNumericValue: 300 }],             // TBT < 300ms
        'speed-index': ['warn', { maxNumericValue: 3500 }],                    // SI < 3.5s

        // 性能分数
        'categories:performance': ['error', { minScore: 0.8 }],      // 性能 >= 80
        'categories:accessibility': ['warn', { minScore: 0.9 }],     // 可访问性 >= 90
        'categories:best-practices': ['warn', { minScore: 0.85 }],   // 最佳实践 >= 85

        // 资源优化
        'resource-summary:script:size': ['warn', { maxNumericValue: 500000 }], // JS < 500KB
        'resource-summary:stylesheet:size': ['warn', { maxNumericValue: 100000 }], // CSS < 100KB
        'resource-summary:image:size': ['warn', { maxNumericValue: 500000 }],  // Images < 500KB

        // 网络请求
        'network-requests': ['warn', { maxNumericValue: 50 }],       // 请求数 < 50
      },
    },
    upload: {
      // Lighthouse CI Server 配置 (如果有)
      // target: 'lhci',
      // serverBaseUrl: 'https://your-lhci-server.example.com',

      // 或者上传到临时公共服务器
      target: 'temporary-public-storage',
    },
  },
};
