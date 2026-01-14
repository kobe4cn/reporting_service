# InsightFlow BI 性能测试

## 测试工具

- **后端 API**: k6 负载测试
- **前端页面**: Lighthouse + Puppeteer

## 安装依赖

```bash
cd tests/performance
npm install

# k6 安装 (macOS)
brew install k6

# k6 安装 (其他系统)
# 参考: https://k6.io/docs/getting-started/installation/
```

## 运行测试

### 后端 API 性能测试

```bash
# 基本运行
npm run test:backend

# 生成 JSON 报告
npm run test:backend:report

# 自定义后端地址
BASE_URL=http://your-api.example.com k6 run api-load-test.js
```

测试场景:
- 预热: 30s 内达到 20 用户
- 增压: 1min 内达到 50 用户
- 峰值: 2min 内达到 100 用户
- 降压: 1min 内降到 50 用户
- 冷却: 30s 内降到 0

性能阈值:
- 95% 请求响应时间 < 3s
- 错误率 < 10%

### 前端性能测试

```bash
# 使用 Puppeteer + Lighthouse
npm run test:frontend

# 使用 Lighthouse CI
npm run test:lighthouse

# 自定义前端地址
BASE_URL=http://localhost:5173 node frontend-perf.js
```

测试页面:
- 登录页 (`/login`)
- 仪表板列表 (`/dashboards`)
- 数据源列表 (`/datasources`)
- NLQ 查询 (`/nlq`)

性能阈值:
- Performance 分数 >= 80
- Accessibility 分数 >= 90
- Best Practices 分数 >= 85
- FCP < 2s
- LCP < 3s
- CLS < 0.1

## 测试报告

### k6 报告

```bash
# 生成 JSON 报告
k6 run --out json=results/k6-results.json api-load-test.js

# 生成 HTML 报告 (需要 k6-reporter)
# 参考: https://github.com/benc-uk/k6-reporter
```

### Lighthouse 报告

```bash
# 生成 HTML 报告
lighthouse http://localhost:5173 --output=html --output-path=./results/lighthouse-report.html

# 使用 Lighthouse CI 上传结果
npx lhci autorun --config=lighthouse.config.js
```

## CI/CD 集成

### GitHub Actions 示例

```yaml
- name: Run Performance Tests
  run: |
    cd tests/performance
    npm ci
    npm run test:frontend
    npm run test:backend
```

## 目录结构

```
tests/performance/
├── api-load-test.js      # k6 后端负载测试
├── frontend-perf.js      # Puppeteer + Lighthouse 前端测试
├── lighthouse.config.js  # Lighthouse CI 配置
├── package.json          # 依赖和脚本
└── results/              # 测试结果输出目录
```
