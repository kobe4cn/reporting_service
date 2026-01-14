/**
 * InsightFlow BI 后端 API 性能测试
 * 使用 k6 进行负载测试
 *
 * 运行命令:
 * k6 run api-load-test.js
 *
 * 带报告:
 * k6 run --out json=results.json api-load-test.js
 */

import http from 'k6/http';
import { check, sleep, group } from 'k6';
import { Rate, Trend } from 'k6/metrics';

// 自定义指标
const errorRate = new Rate('errors');
const queryDuration = new Trend('query_duration');
const dashboardLoadTime = new Trend('dashboard_load_time');

// 测试配置
export const options = {
  stages: [
    { duration: '30s', target: 20 },   // 预热：30秒内达到 20 用户
    { duration: '1m', target: 50 },    // 增压：1分钟内达到 50 用户
    { duration: '2m', target: 100 },   // 峰值：2分钟内达到 100 用户
    { duration: '1m', target: 50 },    // 降压：1分钟内降到 50 用户
    { duration: '30s', target: 0 },    // 冷却：30秒内降到 0
  ],
  thresholds: {
    http_req_duration: ['p(95)<3000'],  // 95% 请求 < 3s
    errors: ['rate<0.1'],                // 错误率 < 10%
    query_duration: ['p(95)<3000'],      // 查询 95% < 3s
    dashboard_load_time: ['p(95)<3000'], // 仪表板加载 95% < 3s
  },
};

const BASE_URL = __ENV.BASE_URL || 'http://localhost:8080';

// 测试数据
const testData = {
  validUser: {
    email: 'test@example.com',
    password: 'test123',
  },
  tenantId: 'test-tenant',
  datasetId: 'test-dataset',
  dashboardId: 'test-dashboard',
};

// 登录获取 token
function login() {
  const res = http.post(`${BASE_URL}/api/v1/auth/login`, JSON.stringify({
    email: testData.validUser.email,
    password: testData.validUser.password,
  }), {
    headers: { 'Content-Type': 'application/json' },
  });

  check(res, {
    '登录成功': (r) => r.status === 200,
    '返回 token': (r) => r.json('token') !== undefined,
  });

  return res.json('token');
}

// 主测试函数
export default function () {
  const token = login();
  const headers = {
    'Content-Type': 'application/json',
    'Authorization': `Bearer ${token}`,
    'X-Tenant-ID': testData.tenantId,
  };

  // 测试组 1: 查询 API
  group('查询 API', () => {
    const startTime = Date.now();

    const queryRes = http.post(`${BASE_URL}/api/v1/query/execute`, JSON.stringify({
      datasetId: testData.datasetId,
      sql: 'SELECT region, SUM(sales) as total FROM sales GROUP BY region LIMIT 100',
    }), { headers });

    const duration = Date.now() - startTime;
    queryDuration.add(duration);

    const success = check(queryRes, {
      '查询成功': (r) => r.status === 200,
      '返回数据': (r) => r.json('data') !== undefined,
      '响应时间 < 3s': (r) => r.timings.duration < 3000,
    });

    errorRate.add(!success);
  });

  sleep(1);

  // 测试组 2: 仪表板 API
  group('仪表板 API', () => {
    const startTime = Date.now();

    // 获取仪表板详情
    const dashboardRes = http.get(`${BASE_URL}/api/v1/dashboards/${testData.dashboardId}`, { headers });

    const duration = Date.now() - startTime;
    dashboardLoadTime.add(duration);

    const success = check(dashboardRes, {
      '获取仪表板成功': (r) => r.status === 200,
      '包含组件': (r) => r.json('widgets') !== undefined,
      '响应时间 < 3s': (r) => r.timings.duration < 3000,
    });

    errorRate.add(!success);
  });

  sleep(1);

  // 测试组 3: 数据源元数据 API
  group('元数据 API', () => {
    const schemasRes = http.get(`${BASE_URL}/api/v1/datasources/test-ds/schemas`, { headers });

    check(schemasRes, {
      '获取 schemas 成功': (r) => r.status === 200,
      '响应时间 < 2s': (r) => r.timings.duration < 2000,
    });

    const tablesRes = http.get(`${BASE_URL}/api/v1/datasources/test-ds/tables`, { headers });

    check(tablesRes, {
      '获取 tables 成功': (r) => r.status === 200,
      '响应时间 < 2s': (r) => r.timings.duration < 2000,
    });
  });

  sleep(1);

  // 测试组 4: NLQ API
  group('NLQ API', () => {
    const nlqRes = http.post(`${BASE_URL}/api/v1/nlq/query`, JSON.stringify({
      question: '显示每个地区的销售总额',
      datasetId: testData.datasetId,
    }), { headers, timeout: '30s' });

    check(nlqRes, {
      'NLQ 查询成功': (r) => r.status === 200,
      '返回 SQL': (r) => r.json('sql') !== undefined,
      '响应时间 < 10s': (r) => r.timings.duration < 10000,
    });
  });

  sleep(2);

  // 测试组 5: 批量操作
  group('批量操作', () => {
    // 批量获取仪表板列表
    const listRes = http.get(`${BASE_URL}/api/v1/dashboards?page=1&size=20`, { headers });

    check(listRes, {
      '列表获取成功': (r) => r.status === 200,
      '返回分页数据': (r) => r.json('items') !== undefined,
      '响应时间 < 2s': (r) => r.timings.duration < 2000,
    });
  });

  sleep(1);
}

// 测试结束时的总结
export function handleSummary(data) {
  return {
    'summary.json': JSON.stringify(data, null, 2),
    stdout: textSummary(data, { indent: ' ', enableColors: true }),
  };
}

function textSummary(data, opts) {
  const checks = data.metrics.checks;
  const http_req_duration = data.metrics.http_req_duration;

  return `
========================================
  InsightFlow BI API 性能测试报告
========================================

请求统计:
  - 总请求数: ${data.metrics.http_reqs.values.count}
  - 失败请求: ${data.metrics.http_req_failed?.values?.passes || 0}

响应时间:
  - 平均: ${http_req_duration.values.avg.toFixed(2)}ms
  - 中位数: ${http_req_duration.values.med.toFixed(2)}ms
  - p95: ${http_req_duration.values['p(95)'].toFixed(2)}ms
  - p99: ${http_req_duration.values['p(99)'].toFixed(2)}ms

检查点:
  - 通过: ${checks?.values?.passes || 0}
  - 失败: ${checks?.values?.fails || 0}
  - 通过率: ${((checks?.values?.rate || 0) * 100).toFixed(2)}%

阈值:
  - http_req_duration p95 < 3s: ${http_req_duration.values['p(95)'] < 3000 ? '✓ 通过' : '✗ 失败'}

========================================
`;
}
