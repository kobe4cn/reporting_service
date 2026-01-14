/**
 * InsightFlow BI 前端性能测试
 * 使用 Puppeteer + Lighthouse 进行自动化性能分析
 *
 * 运行命令:
 * node frontend-perf.js
 *
 * 依赖安装:
 * npm install puppeteer lighthouse
 */

const puppeteer = require('puppeteer');
const lighthouse = require('lighthouse');
const fs = require('fs');
const path = require('path');

const BASE_URL = process.env.BASE_URL || 'http://localhost:5173';

// 测试配置
const testConfig = {
  // 登录凭证
  credentials: {
    email: 'admin@example.com',
    password: 'admin123',
  },
  // 要测试的页面
  pages: [
    { name: 'login', path: '/login', requiresAuth: false },
    { name: 'dashboards', path: '/dashboards', requiresAuth: true },
    { name: 'datasources', path: '/datasources', requiresAuth: true },
    { name: 'nlq', path: '/nlq', requiresAuth: true },
  ],
  // Lighthouse 配置
  lighthouseConfig: {
    extends: 'lighthouse:default',
    settings: {
      formFactor: 'desktop',
      screenEmulation: { disabled: true },
      throttlingMethod: 'provided',
      onlyCategories: ['performance', 'accessibility', 'best-practices'],
    },
  },
  // 性能阈值
  thresholds: {
    performance: 80,
    accessibility: 90,
    'best-practices': 85,
    fcp: 2000,  // First Contentful Paint
    lcp: 3000,  // Largest Contentful Paint
    cls: 0.1,   // Cumulative Layout Shift
    tbt: 300,   // Total Blocking Time
  },
};

async function runLighthouse(browser, url, config) {
  const { lhr } = await lighthouse(url, {
    port: new URL(browser.wsEndpoint()).port,
    output: 'json',
    logLevel: 'error',
  }, config);

  return {
    scores: {
      performance: Math.round(lhr.categories.performance.score * 100),
      accessibility: Math.round(lhr.categories.accessibility.score * 100),
      'best-practices': Math.round(lhr.categories['best-practices'].score * 100),
    },
    metrics: {
      fcp: lhr.audits['first-contentful-paint'].numericValue,
      lcp: lhr.audits['largest-contentful-paint'].numericValue,
      cls: lhr.audits['cumulative-layout-shift'].numericValue,
      tbt: lhr.audits['total-blocking-time'].numericValue,
      si: lhr.audits['speed-index'].numericValue,
      tti: lhr.audits['interactive'].numericValue,
    },
    audits: {
      'render-blocking-resources': lhr.audits['render-blocking-resources'].numericValue,
      'unused-javascript': lhr.audits['unused-javascript']?.numericValue || 0,
      'unused-css-rules': lhr.audits['unused-css-rules']?.numericValue || 0,
    },
  };
}

async function login(page, credentials) {
  await page.goto(`${BASE_URL}/login`);
  await page.waitForSelector('input[name="email"]');

  await page.type('input[name="email"]', credentials.email);
  await page.type('input[name="password"]', credentials.password);
  await page.click('button[type="submit"]');

  // 等待登录完成
  await page.waitForNavigation({ waitUntil: 'networkidle0' });
}

async function runTests() {
  console.log('=========================================');
  console.log('  InsightFlow BI 前端性能测试');
  console.log('=========================================\n');

  const browser = await puppeteer.launch({
    headless: 'new',
    args: ['--no-sandbox', '--disable-gpu'],
  });

  const results = [];
  let hasFailures = false;

  try {
    // 创建页面用于登录
    const page = await browser.newPage();

    // 测试登录页 (不需要认证)
    const loginPage = testConfig.pages.find(p => !p.requiresAuth);
    if (loginPage) {
      console.log(`测试页面: ${loginPage.name}`);
      const result = await runLighthouse(
        browser,
        `${BASE_URL}${loginPage.path}`,
        testConfig.lighthouseConfig
      );
      result.page = loginPage.name;
      results.push(result);
      printResult(result, testConfig.thresholds);
    }

    // 登录
    console.log('\n正在登录...');
    await login(page, testConfig.credentials);
    console.log('登录成功\n');

    // 测试需要认证的页面
    for (const testPage of testConfig.pages.filter(p => p.requiresAuth)) {
      console.log(`测试页面: ${testPage.name}`);

      // 先导航到页面以确保 cookies 被设置
      await page.goto(`${BASE_URL}${testPage.path}`, { waitUntil: 'networkidle0' });

      const result = await runLighthouse(
        browser,
        `${BASE_URL}${testPage.path}`,
        testConfig.lighthouseConfig
      );
      result.page = testPage.name;
      results.push(result);

      const failed = printResult(result, testConfig.thresholds);
      if (failed) hasFailures = true;
    }

  } finally {
    await browser.close();
  }

  // 保存结果
  const reportPath = path.join(__dirname, 'frontend-perf-results.json');
  fs.writeFileSync(reportPath, JSON.stringify(results, null, 2));
  console.log(`\n结果已保存到: ${reportPath}`);

  // 打印总结
  printSummary(results);

  // 返回退出码
  process.exit(hasFailures ? 1 : 0);
}

function printResult(result, thresholds) {
  let failed = false;

  console.log(`  分数:`);
  for (const [key, score] of Object.entries(result.scores)) {
    const threshold = thresholds[key];
    const status = score >= threshold ? '✓' : '✗';
    if (score < threshold) failed = true;
    console.log(`    ${status} ${key}: ${score} (阈值: ${threshold})`);
  }

  console.log(`  Core Web Vitals:`);
  console.log(`    - FCP: ${result.metrics.fcp.toFixed(0)}ms (阈值: ${thresholds.fcp}ms)`);
  console.log(`    - LCP: ${result.metrics.lcp.toFixed(0)}ms (阈值: ${thresholds.lcp}ms)`);
  console.log(`    - CLS: ${result.metrics.cls.toFixed(3)} (阈值: ${thresholds.cls})`);
  console.log(`    - TBT: ${result.metrics.tbt.toFixed(0)}ms (阈值: ${thresholds.tbt}ms)`);
  console.log('');

  return failed;
}

function printSummary(results) {
  console.log('\n=========================================');
  console.log('  测试总结');
  console.log('=========================================');

  const avgScores = {
    performance: 0,
    accessibility: 0,
    'best-practices': 0,
  };

  for (const result of results) {
    avgScores.performance += result.scores.performance;
    avgScores.accessibility += result.scores.accessibility;
    avgScores['best-practices'] += result.scores['best-practices'];
  }

  const count = results.length;
  console.log(`\n平均分数 (${count} 个页面):`);
  console.log(`  - 性能: ${(avgScores.performance / count).toFixed(1)}`);
  console.log(`  - 可访问性: ${(avgScores.accessibility / count).toFixed(1)}`);
  console.log(`  - 最佳实践: ${(avgScores['best-practices'] / count).toFixed(1)}`);
  console.log('');
}

// 运行测试
runTests().catch(console.error);
