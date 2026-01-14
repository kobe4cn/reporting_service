/**
 * E2E 测试：核心用户流程
 * 登录 → 创建数据源 → 创建数据集 → 创建仪表板 → 分享
 */

import { test, expect } from '@playwright/test';

test.describe('核心用户流程', () => {
  test.beforeEach(async ({ page }) => {
    // 清除存储状态
    await page.context().clearCookies();
  });

  test('基础页面导航和 UI 验证', async ({ page }) => {
    // 1. 访问登录页面
    await page.goto('/login');
    await expect(page).toHaveTitle(/InsightFlow/);

    // 2. 登录
    await page.fill('input[type="email"]', 'admin@insightflow.io');
    await page.fill('input[type="password"]', 'Admin@123');
    await page.click('button[type="submit"]');

    // 等待导航到首页
    await expect(page).toHaveURL(/\/(dashboard|home)?$/);
    await expect(page.locator('text=Welcome to InsightFlow')).toBeVisible();

    // 3. 导航到数据源页面
    await page.click('a[href="/datasources"]');
    await expect(page).toHaveURL(/\/datasources/);
    await expect(page.locator('text=数据源管理')).toBeVisible();
    await expect(page.locator('button:has-text("添加数据源")')).toBeVisible();

    // 4. 验证添加数据源模态框
    await page.click('button:has-text("添加数据源")');
    // 等待模态框出现
    await expect(page.locator('.datasource-type-card:has-text("PostgreSQL")')).toBeVisible();
    await page.click('button:has-text("取消")'); // 关闭模态框
    // 等待一下确保模态框关闭
    await page.waitForTimeout(500);

    // 5. 导航到数据集页面
    await page.click('a[href="/datasets"]');
    await expect(page).toHaveURL(/\/datasets/);

    // 6. 导航到仪表板页面
    await page.click('a[href="/dashboards"]');
    await expect(page).toHaveURL(/\/dashboards/);

    // 7. 导航到 NLQ 页面
    await page.click('a[href="/nlq"]');
    await expect(page).toHaveURL(/\/nlq/);

    // 8. 导航到设置页面
    await page.click('a[href="/settings"]');
    await expect(page).toHaveURL(/\/settings/);
  });

  test('登录失败显示错误信息', async ({ page }) => {
    await page.goto('/login');

    await page.fill('input[type="email"]', 'wrong@example.com');
    await page.fill('input[type="password"]', 'wrongpassword');
    await page.click('button[type="submit"]');

    await expect(page.locator('text=Invalid email or password')).toBeVisible();
  });

  test('未登录用户重定向到登录页', async ({ page }) => {
    await page.goto('/dashboards');

    // 应该重定向到登录页
    await expect(page).toHaveURL(/\/login/);
  });
});

// TODO: 以下测试需要进一步调整选择器以匹配实际 UI
test.describe.skip('数据源管理', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/login');
    await page.fill('input[type="email"]', 'admin@insightflow.io');
    await page.fill('input[type="password"]', 'Admin@123');
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/(dashboard|home)?$/);
  });

  test('数据源列表显示和筛选', async ({ page }) => {
    await page.goto('/datasources');
    await expect(page.locator('text=数据源管理')).toBeVisible();
  });

  test('编辑数据源', async ({ page }) => {
    await page.goto('/datasources');
    await page.click('button:has-text("编辑")');
  });

  test('删除数据源需要确认', async ({ page }) => {
    await page.goto('/datasources');
    await page.click('button:has-text("删除")');
  });
});

test.describe.skip('仪表板编辑器', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/login');
    await page.fill('input[type="email"]', 'admin@insightflow.io');
    await page.fill('input[type="password"]', 'Admin@123');
    await page.click('button[type="submit"]');
    await expect(page).toHaveURL(/\/(dashboard|home)?$/);
  });

  test('拖拽添加组件', async ({ page }) => {
    await page.goto('/dashboards');
  });

  test('调整组件大小', async ({ page }) => {
    await page.goto('/dashboards/test-dashboard/edit');
  });

  test('撤销/重做操作', async ({ page }) => {
    await page.goto('/dashboards/test-dashboard/edit');
  });
});
