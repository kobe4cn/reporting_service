/**
 * E2E 测试：NLQ 查询流程
 * 打开 NLQ → 输入自然语言 → 查看结果 → 保存为图表
 *
 * TODO: 需要调整选择器和测试数据后启用
 */

import { test, expect } from '@playwright/test';

test.describe.skip('NLQ 自然语言查询', () => {
  test.beforeEach(async ({ page }) => {
    // 登录
    await page.goto('/login');
    await page.fill('input[type="email"]', 'admin@insightflow.io');
    await page.fill('input[type="password"]', 'Admin@123');
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/(dashboard|home)?$/);
  });

  test('基本 NLQ 查询流程', async ({ page }) => {
    // 1. 导航到 NLQ 页面
    await page.click('text=智能查询');
    await expect(page).toHaveURL(/\/nlq/);

    // 2. 选择数据集
    await page.click('text=选择数据集');
    await page.click('text=销售数据');

    // 3. 输入自然语言问题
    const queryInput = page.locator('textarea[placeholder*="输入问题"]');
    await queryInput.fill('显示每个地区的销售总额');

    // 4. 提交查询
    await page.click('button:has-text("查询")');

    // 5. 等待结果
    await expect(page.locator('[data-testid="query-result"]')).toBeVisible({
      timeout: 30000,
    });

    // 6. 验证 SQL 显示
    await expect(page.locator('text=SELECT')).toBeVisible();

    // 7. 验证图表显示
    await expect(page.locator('[data-testid="result-chart"]')).toBeVisible();
  });

  test('保存查询结果为图表', async ({ page }) => {
    await page.goto('/nlq');

    // 执行查询
    await page.click('text=选择数据集');
    await page.click('text=销售数据');
    await page.fill('textarea[placeholder*="输入问题"]', '显示月度销售趋势');
    await page.click('button:has-text("查询")');

    await expect(page.locator('[data-testid="query-result"]')).toBeVisible({
      timeout: 30000,
    });

    // 点击保存为图表
    await page.click('button:has-text("保存为图表")');

    // 填写图表信息
    await page.fill('input[name="chartName"]', 'NLQ生成的销售趋势图');
    await page.click('text=选择仪表板');
    await page.click('text=测试仪表板');

    // 确认保存
    await page.click('button:has-text("保存")');

    // 验证成功提示
    await expect(page.locator('text=图表已保存')).toBeVisible();
  });

  test('查询历史记录', async ({ page }) => {
    await page.goto('/nlq');

    // 查看历史记录
    await page.click('text=查询历史');

    // 验证历史列表显示
    await expect(page.locator('[data-testid="query-history"]')).toBeVisible();

    // 点击历史记录重新执行
    await page.click('[data-testid="history-item"]:first-child');

    // 验证查询被填充
    const queryInput = page.locator('textarea[placeholder*="输入问题"]');
    await expect(queryInput).not.toBeEmpty();
  });

  test('多轮对话查询', async ({ page }) => {
    await page.goto('/nlq');

    // 选择数据集
    await page.click('text=选择数据集');
    await page.click('text=销售数据');

    // 第一轮查询
    await page.fill('textarea[placeholder*="输入问题"]', '显示销售总额');
    await page.click('button:has-text("查询")');
    await expect(page.locator('[data-testid="query-result"]')).toBeVisible({
      timeout: 30000,
    });

    // 第二轮追问
    await page.fill('textarea[placeholder*="输入问题"]', '按月份分组');
    await page.click('button:has-text("查询")');

    // 验证结果更新
    await expect(page.locator('text=GROUP BY')).toBeVisible();
  });

  test('查询建议功能', async ({ page }) => {
    await page.goto('/nlq');

    // 选择数据集
    await page.click('text=选择数据集');
    await page.click('text=销售数据');

    // 开始输入
    await page.fill('textarea[placeholder*="输入问题"]', '显示');

    // 等待建议出现
    await expect(page.locator('[data-testid="suggestions"]')).toBeVisible();

    // 点击建议
    await page.click('[data-testid="suggestion-item"]:first-child');

    // 验证输入框已填充
    const queryInput = page.locator('textarea[placeholder*="输入问题"]');
    const value = await queryInput.inputValue();
    expect(value.length).toBeGreaterThan(2);
  });

  test('查询结果导出', async ({ page }) => {
    await page.goto('/nlq');

    // 执行查询
    await page.click('text=选择数据集');
    await page.click('text=销售数据');
    await page.fill('textarea[placeholder*="输入问题"]', '显示所有销售记录');
    await page.click('button:has-text("查询")');

    await expect(page.locator('[data-testid="query-result"]')).toBeVisible({
      timeout: 30000,
    });

    // 导出 CSV
    await page.click('button:has-text("导出")');
    await page.click('text=CSV');

    // 验证下载开始（通过监听下载事件）
    const downloadPromise = page.waitForEvent('download');
    await page.click('text=确认导出');
    const download = await downloadPromise;

    expect(download.suggestedFilename()).toContain('.csv');
  });

  test('错误处理 - 无效查询', async ({ page }) => {
    await page.goto('/nlq');

    // 选择数据集
    await page.click('text=选择数据集');
    await page.click('text=销售数据');

    // 输入无法理解的查询
    await page.fill('textarea[placeholder*="输入问题"]', 'asdfghjkl');
    await page.click('button:has-text("查询")');

    // 验证错误提示
    await expect(page.locator('text=无法理解您的问题')).toBeVisible({
      timeout: 30000,
    });
  });

  test('SQL 预览和编辑', async ({ page }) => {
    await page.goto('/nlq');

    // 执行查询
    await page.click('text=选择数据集');
    await page.click('text=销售数据');
    await page.fill('textarea[placeholder*="输入问题"]', '显示销售总额');
    await page.click('button:has-text("查询")');

    await expect(page.locator('[data-testid="query-result"]')).toBeVisible({
      timeout: 30000,
    });

    // 展开 SQL 编辑器
    await page.click('text=编辑 SQL');

    // 验证 SQL 编辑器可见
    await expect(page.locator('[data-testid="sql-editor"]')).toBeVisible();

    // 修改 SQL
    const sqlEditor = page.locator('[data-testid="sql-editor"] textarea');
    await sqlEditor.fill('SELECT COUNT(*) as total FROM sales');

    // 重新执行
    await page.click('button:has-text("执行 SQL")');

    // 验证结果更新
    await expect(page.locator('text=total')).toBeVisible();
  });
});
