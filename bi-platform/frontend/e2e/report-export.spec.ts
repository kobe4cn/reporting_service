/**
 * E2E 测试：报表导出流程
 * 打开报表 → 配置参数 → 导出 PDF → 下载
 *
 * TODO: 需要调整选择器和测试数据后启用
 */

import { test, expect } from '@playwright/test';

test.describe.skip('报表导出', () => {
  test.beforeEach(async ({ page }) => {
    // 登录
    await page.goto('/login');
    await page.fill('input[type="email"]', 'admin@insightflow.io');
    await page.fill('input[type="password"]', 'Admin@123');
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/(dashboard|home)?$/);
  });

  test('导出仪表板为 PDF', async ({ page }) => {
    // 1. 导航到仪表板
    await page.goto('/dashboards');
    await page.click('text=销售分析仪表板');

    // 2. 点击导出按钮
    await page.click('button:has-text("导出")');

    // 3. 选择 PDF 格式
    await page.click('text=PDF');

    // 4. 配置导出选项
    await page.click('text=A4');
    await page.click('text=横向');

    // 5. 确认导出
    const downloadPromise = page.waitForEvent('download');
    await page.click('button:has-text("导出")');
    const download = await downloadPromise;

    // 6. 验证下载
    expect(download.suggestedFilename()).toContain('.pdf');
  });

  test('导出仪表板为 PNG', async ({ page }) => {
    await page.goto('/dashboards');
    await page.click('text=销售分析仪表板');

    await page.click('button:has-text("导出")');
    await page.click('text=PNG');

    const downloadPromise = page.waitForEvent('download');
    await page.click('button:has-text("导出")');
    const download = await downloadPromise;

    expect(download.suggestedFilename()).toContain('.png');
  });

  test('导出数据为 Excel', async ({ page }) => {
    await page.goto('/dashboards');
    await page.click('text=销售分析仪表板');

    // 选择图表组件
    await page.click('[data-widget-type="table"]');

    // 点击组件导出
    await page.click('button[aria-label="导出数据"]');
    await page.click('text=Excel');

    const downloadPromise = page.waitForEvent('download');
    await page.click('button:has-text("导出")');
    const download = await downloadPromise;

    expect(download.suggestedFilename()).toMatch(/\.(xlsx|xls)$/);
  });

  test('导出数据为 CSV', async ({ page }) => {
    await page.goto('/dashboards');
    await page.click('text=销售分析仪表板');

    await page.click('[data-widget-type="table"]');
    await page.click('button[aria-label="导出数据"]');
    await page.click('text=CSV');

    const downloadPromise = page.waitForEvent('download');
    await page.click('button:has-text("导出")');
    const download = await downloadPromise;

    expect(download.suggestedFilename()).toContain('.csv');
  });
});

test.describe.skip('报表调度', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/login');
    await page.fill('input[type="email"]', 'admin@insightflow.io');
    await page.fill('input[type="password"]', 'Admin@123');
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/(dashboard|home)?$/);
  });

  test('创建定时报表', async ({ page }) => {
    // 导航到报表页面
    await page.goto('/reports');

    // 创建新报表
    await page.click('button:has-text("创建报表")');

    // 选择仪表板
    await page.click('text=选择仪表板');
    await page.click('text=销售分析仪表板');

    // 配置报表名称
    await page.fill('input[name="name"]', '每日销售报表');

    // 配置调度
    await page.click('text=调度设置');
    await page.click('text=每天');
    await page.fill('input[name="time"]', '08:00');

    // 配置收件人
    await page.click('text=添加收件人');
    await page.fill('input[name="email"]', 'manager@example.com');
    await page.click('button:has-text("添加")');

    // 保存报表
    await page.click('button:has-text("保存")');

    // 验证创建成功
    await expect(page.locator('text=每日销售报表')).toBeVisible();
  });

  test('编辑报表调度', async ({ page }) => {
    await page.goto('/reports');

    // 点击编辑
    await page.click('[data-testid="report-item"]:first-child');
    await page.click('button:has-text("编辑")');

    // 修改调度频率
    await page.click('text=调度设置');
    await page.click('text=每周');
    await page.click('text=周一');

    // 保存
    await page.click('button:has-text("保存")');

    // 验证更新成功
    await expect(page.locator('text=保存成功')).toBeVisible();
  });

  test('手动触发报表', async ({ page }) => {
    await page.goto('/reports');

    // 选择报表
    await page.click('[data-testid="report-item"]:first-child');

    // 点击立即发送
    await page.click('button:has-text("立即发送")');

    // 确认发送
    await page.click('button:has-text("确认")');

    // 验证发送中状态
    await expect(page.locator('text=发送中')).toBeVisible();

    // 等待发送完成
    await expect(page.locator('text=发送成功')).toBeVisible({ timeout: 30000 });
  });

  test('查看报表历史', async ({ page }) => {
    await page.goto('/reports');

    // 选择报表
    await page.click('[data-testid="report-item"]:first-child');

    // 查看历史
    await page.click('text=发送历史');

    // 验证历史列表
    await expect(page.locator('[data-testid="history-list"]')).toBeVisible();
    await expect(page.locator('[data-testid="history-item"]')).toHaveCount(1);
  });

  test('暂停和恢复报表调度', async ({ page }) => {
    await page.goto('/reports');

    // 选择报表
    await page.click('[data-testid="report-item"]:first-child');

    // 暂停调度
    await page.click('button:has-text("暂停")');
    await expect(page.locator('text=已暂停')).toBeVisible();

    // 恢复调度
    await page.click('button:has-text("恢复")');
    await expect(page.locator('text=已启用')).toBeVisible();
  });

  test('删除报表', async ({ page }) => {
    await page.goto('/reports');

    // 选择报表
    await page.click('[data-testid="report-item"]:first-child');

    // 删除
    await page.click('button:has-text("删除")');

    // 确认删除
    await page.click('button:has-text("确认删除")');

    // 验证删除成功
    await expect(page.locator('text=删除成功')).toBeVisible();
  });
});

test.describe.skip('报表参数化', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/login');
    await page.fill('input[type="email"]', 'admin@insightflow.io');
    await page.fill('input[type="password"]', 'Admin@123');
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/(dashboard|home)?$/);
  });

  test('带参数的报表导出', async ({ page }) => {
    await page.goto('/dashboards');
    await page.click('text=销售分析仪表板');

    // 设置筛选条件
    await page.click('text=筛选');
    await page.click('text=日期范围');
    await page.fill('input[name="startDate"]', '2024-01-01');
    await page.fill('input[name="endDate"]', '2024-12-31');
    await page.click('button:has-text("应用")');

    // 导出带参数的报表
    await page.click('button:has-text("导出")');
    await page.click('text=PDF');

    // 验证参数信息显示在导出预览中
    await expect(page.locator('text=日期范围: 2024-01-01 至 2024-12-31')).toBeVisible();

    const downloadPromise = page.waitForEvent('download');
    await page.click('button:has-text("导出")');
    const download = await downloadPromise;

    expect(download.suggestedFilename()).toContain('.pdf');
  });

  test('报表模板保存', async ({ page }) => {
    await page.goto('/dashboards');
    await page.click('text=销售分析仪表板');

    // 设置筛选条件
    await page.click('text=筛选');
    await page.click('text=地区');
    await page.click('text=华东');
    await page.click('button:has-text("应用")');

    // 保存为模板
    await page.click('button:has-text("导出")');
    await page.click('text=保存为模板');

    await page.fill('input[name="templateName"]', '华东地区销售报表');
    await page.click('button:has-text("保存")');

    // 验证模板保存成功
    await expect(page.locator('text=模板保存成功')).toBeVisible();
  });
});
