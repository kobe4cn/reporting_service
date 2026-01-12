# InsightFlow BI 平台 - 测试策略与实施计划

**版本**: 1.0  
**创建日期**: 2026-01-12  
**负责团队**: QA团队 + 全栈开发团队

---

## 测试策略概述

### 核心目标

1. **覆盖率目标**：从0%提升到80%（12周内）
2. **质量保证**：建立完整的测试金字塔
3. **自动化优先**：90%的测试自动化
4. **持续集成**：每次提交必须通过所有测试

### 测试金字塔

```
       ┌─────────┐
       │  E2E    │  10% - 关键用户流程
       │  Tests   │
       └────┬─────┘
            ↓
       ┌─────────┐
       │Integration│ 30% - API和数据库集成
       │  Tests   │
       └────┬─────┘
            ↓
       ┌─────────┐
       │  Unit    │  60% - 函数和组件测试
       │  Tests   │
       └─────────┘
```

---

## 后端测试策略

### 1. 单元测试（目标：覆盖率75%）

#### 测试框架选择

**Rust生态**：
- `tokio-test`：异步运行时测试
- `mockall`：Mock框架
- `proptest`：属性测试
- `criterion`：基准测试

#### 测试组织结构

```
backend/
├── api-gateway/
│   └── src/
│       └── __tests__/
│           ├── mod.rs
│           ├── auth_test.rs
│           ├── routing_test.rs
│           ├── rate_limit_test.rs
│           └── cors_test.rs
├── auth-service/
│   └── src/
│       ├── __tests__/
│       │   ├── mod.rs
│       │   ├── auth_test.rs
│       │   ├── jwt_test.rs
│       │   ├── oauth_test.rs
│       │   └── password_test.rs
│       └── handlers/
│           └── __tests__/
│               ├── register_test.rs
│               ├── login_test.rs
│               ├── refresh_test.rs
│               └── logout_test.rs
├── query-engine/
│   └── src/
│       ├── __tests__/
│       │   ├── mod.rs
│       │   ├── parser_test.rs
│       │   ├── optimizer_test.rs
│       │   └── executor_test.rs
│       └── services/
│           └── __tests__/
│               ├── query_service_test.rs
│               └── cache_service_test.rs
└── shared/
    └── common/
        └── __tests__/
            ├── mod.rs
            ├── error_test.rs
            └── validation_test.rs
```

#### 单元测试示例

**Auth Service单元测试**：
```rust
// backend/auth-service/src/handlers/__tests__/register_test.rs

use super::*;
use auth_service::models::CreateUser;
use mockall::predicate::*;
use tokio_test;

#[cfg(test)]
mod tests {
    use super::*;

    struct TestAppState {
        mock_db: MockDatabase,
        mock_email: MockEmailService,
    }

    impl TestAppState {
        fn new() -> Self {
            let mut mock_db = MockDatabase::new();
            let mut mock_email = MockEmailService::new();

            // 配置Mock行为
            mock_db
                .expect_user_exists_by_email()
                .with(eq("test@example.com"))
                .returning(|_| Ok(false));

            mock_db
                .expect_user_exists_by_username()
                .with(eq("testuser"))
                .returning(|_| Ok(false));

            mock_db
                .expect_create_user()
                .with(always())
                .returning(|_| {
                    Ok(User {
                        id: "user-123".to_string(),
                        email: "test@example.com".to_string(),
                        username: "testuser".to_string(),
                        password_hash: "hashed_password".to_string(),
                        created_at: chrono::Utc::now(),
                        updated_at: chrono::Utc::now(),
                    })
                });

            Self {
                mock_db,
                mock_email,
            }
        }
    }

    #[tokio::test]
    async fn test_register_success() {
        // Arrange
        let test_state = TestAppState::new();
        let req = RegisterRequest {
            email: "test@example.com".to_string(),
            password: "SecurePass123!".to_string(),
            username: "testuser".to_string(),
        };

        // Act
        let result = register(State(test_state), Json(req)).await;

        // Assert
        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_register_duplicate_email() {
        // Arrange
        let mut test_state = TestAppState::new();
        test_state.mock_db
            .expect_user_exists_by_email()
            .with(eq("existing@example.com"))
            .returning(|_| Ok(true));

        let req = RegisterRequest {
            email: "existing@example.com".to_string(),
            password: "SecurePass123!".to_string(),
            username: "newuser".to_string(),
        };

        // Act
        let result = register(State(test_state), Json(req)).await;

        // Assert
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn test_register_weak_password() {
        // Arrange
        let test_state = TestAppState::new();
        let req = RegisterRequest {
            email: "test@example.com".to_string(),
            password: "weak".to_string(),  // 太短，缺少大小写和数字
            username: "testuser".to_string(),
        };

        // Act
        let result = register(State(test_state), Json(req)).await;

        // Assert
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_register_invalid_email() {
        // Arrange
        let test_state = TestAppState::new();
        let req = RegisterRequest {
            email: "invalid-email".to_string(),  // 无效邮箱格式
            password: "SecurePass123!".to_string(),
            username: "testuser".to_string(),
        };

        // Act
        let result = register(State(test_state), Json(req)).await;

        // Assert
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.status(), StatusCode::BAD_REQUEST);
    }
}
```

**Query Engine单元测试**：
```rust
// backend/query-engine/src/__tests__/parser_test.rs

use query_engine::parser::SqlParser;
use query_engine::ast::{Query, SelectStatement};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_select() {
        let parser = SqlParser::new();
        let sql = "SELECT id, name FROM users WHERE age > 18";

        let result = parser.parse(sql);

        assert!(result.is_ok());
        let query = result.unwrap();
        
        assert_eq!(query.tables, vec!["users"]);
        assert_eq!(query.columns, vec!["id", "name"]);
        assert_eq!(query.where_clause, Some("age > 18".to_string()));
    }

    #[test]
    fn test_parse_select_with_join() {
        let parser = SqlParser::new();
        let sql = "SELECT u.name, o.order_id FROM users u JOIN orders o ON u.id = o.user_id";

        let result = parser.parse(sql);

        assert!(result.is_ok());
        let query = result.unwrap();
        
        assert_eq!(query.tables, vec!["users", "orders"]);
        assert!(query.joins.is_some());
    }

    #[test]
    fn test_parse_invalid_sql() {
        let parser = SqlParser::new();
        let sql = "SELECT FROM users";  // 无效SQL：缺少列名

        let result = parser.parse(sql);

        assert!(result.is_err());
    }

    // 属性测试：验证大量随机输入
    proptest::proptest! {
        #[test]
        fn parse_select_with_various_columns(columns in prop::collection::vec(".*", 1..10)) {
            let parser = SqlParser::new();
            let sql = format!("SELECT {} FROM users", columns.join(", "));

            let result = parser.parse(&sql);

            // 至少应该可以解析列名
            assert!(result.is_ok() || result.unwrap_err().to_string().contains("column"));
        }
    }
}
```

### 2. 集成测试（目标：覆盖率50%）

#### 测试工具选择

- `sqlx`：数据库测试
- `redis-test`：Redis测试
- `testcontainers`：容器化测试环境

#### 集成测试示例

**数据库集成测试**：
```rust
// backend/auth-service/src/__tests__/integration_test.rs

use sqlx::{PgPool, Pool, Postgres};
use testcontainers::clients::Cli;
use testcontainers::images::postgres::Postgres as PostgresImage;
use auth_service::services::AuthService;

#[cfg(test)]
mod integration_tests {
    use super::*;

    async fn setup_test_db() -> PgPool {
        // 启动PostgreSQL容器
        let docker = Cli::default();
        let node = docker.run(PostgresImage::default());

        let connection_string = format!(
            "postgres://postgres:password@localhost:{}/test_db",
            node.get_host_port_ipv4(5432)
        );

        // 等待数据库就绪
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

        // 运行迁移
        sqlx::migrate!("./migrations")
            .run(&connection_string)
            .await
            .expect("Failed to run migrations");

        // 创建连接池
        Pool::connect(&connection_string)
            .await
            .expect("Failed to connect to database")
    }

    #[tokio::test]
    async fn test_user_registration_with_database() {
        // Arrange
        let pool = setup_test_db().await;
        let auth_service = AuthService::new(pool.clone());

        let email = "integration@example.com";
        let password = "SecurePass123!";

        // Act
        let result = auth_service
            .register(email.to_string(), password.to_string())
            .await;

        // Assert
        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.email, email);

        // 验证用户确实在数据库中
        let row = sqlx::query!("SELECT * FROM users WHERE email = $1", email)
            .fetch_one(&pool)
            .await
            .expect("Failed to fetch user");

        assert_eq!(row.email, email);
    }

    #[tokio::test]
    async fn test_user_login_with_database() {
        // Arrange
        let pool = setup_test_db().await;
        let auth_service = AuthService::new(pool.clone());

        let email = "login@example.com";
        let password = "LoginPass123!";
        
        auth_service.register(email.to_string(), password.to_string()).await.unwrap();

        // Act
        let result = auth_service
            .login(email.to_string(), password.to_string())
            .await;

        // Assert
        assert!(result.is_ok());
        let token = result.unwrap();
        assert!(!token.access_token.is_empty());
    }
}
```

**Redis集成测试**：
```rust
// backend/cache-service/src/__tests__/redis_test.rs

use redis::{Client, AsyncCommands};
use cache_service::services::CacheService;

#[cfg(test)]
mod redis_tests {
    use super::*;

    async fn setup_redis() -> Client {
        let redis_url = "redis://127.0.0.1:6379";
        Client::open(redis_url)
            .expect("Failed to connect to Redis")
    }

    #[tokio::test]
    async fn test_cache_set_get() {
        // Arrange
        let redis_client = setup_redis().await;
        let cache_service = CacheService::new(redis_client);

        let key = "test_key";
        let value = "test_value";
        let ttl = 60;

        // Act - Set
        let set_result = cache_service
            .set(key.to_string(), value.to_string(), ttl)
            .await;

        // Assert - Set
        assert!(set_result.is_ok());

        // Act - Get
        let get_result = cache_service.get(key.to_string()).await;

        // Assert - Get
        assert!(get_result.is_ok());
        assert_eq!(get_result.unwrap(), Some(value.to_string()));
    }

    #[tokio::test]
    async fn test_cache_delete() {
        // Arrange
        let redis_client = setup_redis().await;
        let cache_service = CacheService::new(redis_client);

        let key = "delete_key";
        cache_service
            .set(key.to_string(), "value".to_string(), 60)
            .await
            .unwrap();

        // Act
        let delete_result = cache_service.delete(key.to_string()).await;

        // Assert
        assert!(delete_result.is_ok());

        let get_result = cache_service.get(key.to_string()).await;
        assert_eq!(get_result.unwrap(), None);
    }

    #[tokio::test]
    async fn test_cache_expiration() {
        // Arrange
        let redis_client = setup_redis().await;
        let cache_service = CacheService::new(redis_client);

        let key = "expire_key";
        cache_service
            .set(key.to_string(), "value".to_string(), 1)  // 1秒过期
            .await
            .unwrap();

        // Wait for expiration
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        // Act
        let get_result = cache_service.get(key.to_string()).await;

        // Assert
        assert_eq!(get_result.unwrap(), None);
    }
}
```

### 3. E2E测试（目标：覆盖率20%）

#### 测试工具选择

- `Playwright`：跨浏览器E2E测试
- `@playwright/test`：测试框架

#### E2E测试示例

**用户注册和登录流程**：
```typescript
// frontend/e2e/auth.spec.ts

import { test, expect } from '@playwright/test';

test.describe('User Authentication', () => {
  test.beforeEach(async ({ page }) => {
    // 每个测试前导航到登录页面
    await page.goto('http://localhost:5173/login');
  });

  test('should register a new user', async ({ page }) => {
    // 点击注册链接
    await page.click('text=Register');

    // 填写注册表单
    await page.fill('input[name="email"]', 'e2e-test@example.com');
    await page.fill('input[name="username"]', 'e2euser');
    await page.fill('input[name="password"]', 'SecurePass123!');
    await page.fill('input[name="confirmPassword"]', 'SecurePass123!');

    // 提交表单
    await page.click('button[type="submit"]');

    // 验证重定向到仪表板
    await expect(page).toHaveURL('http://localhost:5173/dashboard');
  });

  test('should login with valid credentials', async ({ page }) => {
    // 填写登录表单
    await page.fill('input[name="email"]', 'test@example.com');
    await page.fill('input[name="password"]', 'SecurePass123!');

    // 提交表单
    await page.click('button[type="submit"]');

    // 验证重定向到仪表板
    await expect(page).toHaveURL('http://localhost:5173/dashboard');
    
    // 验证用户信息显示
    await expect(page.locator('text=Welcome, testuser')).toBeVisible();
  });

  test('should show error with invalid credentials', async ({ page }) => {
    // 填写错误密码
    await page.fill('input[name="email"]', 'test@example.com');
    await page.fill('input[name="password"]', 'WrongPassword');

    // 提交表单
    await page.click('button[type="submit"]');

    // 验证错误消息显示
    await expect(page.locator('text=Invalid email or password')).toBeVisible();
    
    // 验证仍在登录页面
    await expect(page).toHaveURL('http://localhost:5173/login');
  });

  test('should logout successfully', async ({ page }) => {
    // 先登录
    await page.fill('input[name="email"]', 'test@example.com');
    await page.fill('input[name="password"]', 'SecurePass123!');
    await page.click('button[type="submit"]');
    await page.waitForURL('http://localhost:5173/dashboard');

    // 点击登出
    await page.click('button:has-text("Logout")');

    // 验证重定向到登录页面
    await expect(page).toHaveURL('http://localhost:5173/login');
  });
});
```

**仪表板创建流程**：
```typescript
// frontend/e2e/dashboard.spec.ts

import { test, expect } from '@playwright/test';

test.describe('Dashboard Management', () => {
  test.beforeEach(async ({ page }) => {
    // 登录
    await page.goto('http://localhost:5173/login');
    await page.fill('input[name="email"]', 'test@example.com');
    await page.fill('input[name="password"]', 'SecurePass123!');
    await page.click('button[type="submit"]');
    await page.waitForURL('http://localhost:5173/dashboard');
  });

  test('should create a new dashboard', async ({ page }) => {
    // 导航到仪表板列表
    await page.click('text=Dashboards');
    await expect(page).toHaveURL(/\/dashboards/);

    // 点击"New Dashboard"按钮
    await page.click('button:has-text("New Dashboard")');

    // 输入仪表板名称
    await page.fill('input[name="dashboardName"]', 'Test Dashboard');

    // 选择模板
    await page.click('text=Blank Template');

    // 点击创建
    await page.click('button:has-text("Create")');

    // 验证导航到仪表板编辑器
    await expect(page).toHaveURL(/\/dashboards\/\w+\/edit/);

    // 验证仪表板标题显示
    await expect(page.locator('text=Test Dashboard')).toBeVisible();
  });

  test('should add a widget to dashboard', async ({ page }) => {
    // 导航到仪表板编辑器
    await page.goto('http://localhost:5173/dashboards/test-dashboard/edit');

    // 点击"Add Widget"按钮
    await page.click('button:has-text("Add Widget")');

    // 选择图表类型
    await page.click('text=Bar Chart');

    // 选择数据源
    await page.selectOption('select[name="dataSource"]', 'sales_data');

    // 选择列
    await page.selectOption('select[name="xAxis"]', 'category');
    await page.selectOption('select[name="yAxis"]', 'revenue');

    // 点击添加
    await page.click('button:has-text("Add to Dashboard")');

    // 验证图表显示
    await expect(page.locator('.widget-container .bar-chart')).toBeVisible();
  });

  test('should save dashboard', async ({ page }) => {
    // 导航到仪表板编辑器
    await page.goto('http://localhost:5173/dashboards/test-dashboard/edit');

    // 修改仪表板
    await page.click('button:has-text("Add Widget")');
    await page.click('text=Bar Chart');
    await page.click('button:has-text("Add to Dashboard")');

    // 点击保存
    await page.click('button:has-text("Save")');

    // 验证成功消息
    await expect(page.locator('text=Dashboard saved successfully')).toBeVisible();
  });
});
```

---

## 前端测试策略

### 1. 组件测试（目标：覆盖率70%）

#### 测试框架选择

- `Vitest`：快速单元测试框架
- `@testing-library/react`：React组件测试
- `@testing-library/user-event`：用户事件模拟

#### 组件测试示例

**按钮组件测试**：
```typescript
// frontend/src/components/common/__tests__/Button.test.tsx

import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import Button from '../Button';

describe('Button Component', () => {
  it('should render button with text', () => {
    render(<Button>Click me</Button>);
    expect(screen.getByRole('button', { name: /click me/i })).toBeInTheDocument();
  });

  it('should call onClick handler when clicked', async () => {
    const handleClick = vi.fn();
    const user = userEvent.setup();
    
    render(<Button onClick={handleClick}>Click me</Button>);
    
    await user.click(screen.getByRole('button'));
    
    expect(handleClick).toHaveBeenCalledTimes(1);
  });

  it('should be disabled when disabled prop is true', () => {
    render(<Button disabled>Click me</Button>);
    expect(screen.getByRole('button')).toBeDisabled();
  });

  it('should not call onClick when disabled', async () => {
    const handleClick = vi.fn();
    const user = userEvent.setup();
    
    render(<Button disabled onClick={handleClick}>Click me</Button>);
    
    await user.click(screen.getByRole('button'));
    
    expect(handleClick).not.toHaveBeenCalled();
  });

  it('should render with variant styles', () => {
    const { rerender } = render(<Button variant="primary">Primary</Button>);
    expect(screen.getByRole('button')).toHaveClass('btn-primary');
    
    rerender(<Button variant="secondary">Secondary</Button>);
    expect(screen.getByRole('button')).toHaveClass('btn-secondary');
  });

  it('should show loading spinner when loading is true', () => {
    render(<Button loading>Click me</Button>);
    expect(screen.getByRole('button')).toHaveClass('btn-loading');
    expect(screen.getByTestId('loading-spinner')).toBeInTheDocument();
  });
});
```

**仪表板编辑器组件测试**：
```typescript
// frontend/src/components/dashboard/__tests__/DashboardEditor.test.tsx

import { describe, it, expect, beforeEach, vi } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import DashboardEditor from '../DashboardEditor';
import * as dashboardService from '../../../services/dashboard.service';

describe('DashboardEditor', () => {
  let queryClient: QueryClient;

  beforeEach(() => {
    queryClient = new QueryClient({
      defaultOptions: {
        queries: { retry: false },
        mutations: { retry: false }
      }
    });
  });

  const renderWithQueryClient = (component: React.ReactElement) => {
    return render(
      <QueryClientProvider client={queryClient}>
        {component}
      </QueryClientProvider>
    );
  };

  it('should render dashboard editor', () => {
    renderWithQueryClient(<DashboardEditor dashboardId="test-dashboard" />);
    expect(screen.getByText('Dashboard Editor')).toBeInTheDocument();
  });

  it('should load dashboard data on mount', async () => {
    const mockDashboard = {
      id: 'test-dashboard',
      name: 'Test Dashboard',
      widgets: []
    };
    
    vi.spyOn(dashboardService, 'getDashboard').mockResolvedValue(mockDashboard);
    
    renderWithQueryClient(<DashboardEditor dashboardId="test-dashboard" />);
    
    await waitFor(() => {
      expect(screen.getByText('Test Dashboard')).toBeInTheDocument();
    });
  });

  it('should add widget when clicking add button', async () => {
    const user = userEvent.setup();
    vi.spyOn(dashboardService, 'addWidget').mockResolvedValue({
      id: 'widget-1',
      type: 'bar-chart',
      config: {}
    });
    
    renderWithQueryClient(<DashboardEditor dashboardId="test-dashboard" />);
    
    await user.click(screen.getByText('Add Widget'));
    await user.click(screen.getByText('Bar Chart'));
    
    await waitFor(() => {
      expect(dashboardService.addWidget).toHaveBeenCalled();
    });
  });

  it('should save dashboard when clicking save button', async () => {
    const user = userEvent.setup();
    vi.spyOn(dashboardService, 'updateDashboard').mockResolvedValue({});
    
    renderWithQueryClient(<DashboardEditor dashboardId="test-dashboard" />);
    
    await user.click(screen.getByText('Save'));
    
    await waitFor(() => {
      expect(dashboardService.updateDashboard).toHaveBeenCalled();
    });
  });
});
```

### 2. Hook测试

**Hook测试示例**：
```typescript
// frontend/src/hooks/__tests__/useDashboards.test.ts

import { describe, it, expect, beforeEach } from 'vitest';
import { renderHook, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import useDashboards from '../useDashboards';
import * as dashboardService from '../../services/dashboard.service';

describe('useDashboards Hook', () => {
  let queryClient: QueryClient;

  beforeEach(() => {
    queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } }
    });
  });

  const wrapper = ({ children }: { children: React.ReactNode }) => (
    <QueryClientProvider client={queryClient}>
      {children}
    </QueryClientProvider>
  );

  it('should return dashboards data', async () => {
    const mockDashboards = [
      { id: '1', name: 'Dashboard 1' },
      { id: '2', name: 'Dashboard 2' }
    ];
    
    vi.spyOn(dashboardService, 'listDashboards').mockResolvedValue(mockDashboards);
    
    const { result } = renderHook(() => useDashboards(), { wrapper });
    
    await waitFor(() => {
      expect(result.current.dashboards).toEqual(mockDashboards);
    });
  });

  it('should be loading initially', () => {
    vi.spyOn(dashboardService, 'listDashboards').mockImplementation(
      () => new Promise(() => {})  // 永不resolve
    );
    
    const { result } = renderHook(() => useDashboards(), { wrapper });
    
    expect(result.current.isLoading).toBe(true);
  });

  it('should handle errors', async () => {
    const error = new Error('Failed to fetch');
    vi.spyOn(dashboardService, 'listDashboards').mockRejectedValue(error);
    
    const { result } = renderHook(() => useDashboards(), { wrapper });
    
    await waitFor(() => {
      expect(result.current.error).toEqual(error);
    });
  });
});
```

### 3. 集成测试

**服务层集成测试**：
```typescript
// frontend/src/services/__tests__/dashboard.service.integration.test.ts

import { describe, it, expect, beforeEach } from 'vitest';
import { setupServer } from 'msw/node';
import { rest } from 'msw';
import dashboardService from '../dashboard.service';

const server = setupServer();

beforeAll(() => server.listen());
afterEach(() => server.resetHandlers());
afterAll(() => server.close());

describe('Dashboard Service Integration', () => {
  beforeEach(() => {
    server.use(
      rest.get('/api/v1/dashboards', (req, res, ctx) => {
        return res(ctx.json([
          { id: '1', name: 'Dashboard 1' },
          { id: '2', name: 'Dashboard 2' }
        ]));
      }),
      
      rest.get('/api/v1/dashboards/:id', (req, res, ctx) => {
        const { id } = req.params;
        return res(ctx.json({ id, name: `Dashboard ${id}` }));
      }),
      
      rest.post('/api/v1/dashboards', (req, res, ctx) => {
        return res(ctx.json({ id: 'new-id', ...req.body }));
      })
    );
  });

  it('should fetch dashboards list', async () => {
    const dashboards = await dashboardService.listDashboards();
    
    expect(dashboards).toEqual([
      { id: '1', name: 'Dashboard 1' },
      { id: '2', name: 'Dashboard 2' }
    ]);
  });

  it('should fetch single dashboard', async () => {
    const dashboard = await dashboardService.getDashboard('1');
    
    expect(dashboard).toEqual({ id: '1', name: 'Dashboard 1' });
  });

  it('should create dashboard', async () => {
    const newDashboard = {
      name: 'New Dashboard',
      widgets: []
    };
    
    const result = await dashboardService.createDashboard(newDashboard);
    
    expect(result).toEqual({ id: 'new-id', ...newDashboard });
  });
});
```

---

## 测试覆盖率目标

### 里程碑规划

| 时间节点 | 单元测试 | 集成测试 | E2E测试 | 总覆盖率 |
|---------|---------|---------|---------|---------|
| Week 2 (Phase 0结束) | 40% | 20% | 5% | 65% |
| Week 5 (Phase 1结束) | 55% | 30% | 10% | 95% |
| Week 9 (Phase 2结束) | 65% | 35% | 15% | 115% |
| Week 12 (Phase 3结束) | 75% | 40% | 20% | 135% |

### 各服务覆盖率目标

**后端服务**：
- `api-gateway`: 70%
- `auth-service`: 75%
- `tenant-service`: 70%
- `datasource-service`: 75%
- `modeling-service`: 70%
- `query-engine`: 80%
- `visualization-service`: 70%
- `report-service`: 70%
- `nlq-service`: 75%
- `streaming-service`: 70%
- `quality-service`: 70%
- `cache-service`: 70%
- `collaboration-service`: 70%
- `embedding-service`: 70%
- `governance-service`: 70%
- `performance-service`: 70%

**前端模块**：
- `components`: 80%
- `hooks`: 75%
- `services`: 70%
- `stores`: 70%
- `pages`: 60%
- `utils`: 80%

---

## 持续集成配置

### GitHub Actions工作流

```yaml
# .github/workflows/test.yml

name: Test Pipeline

on:
  push:
    branches: [main, develop]
  pull_request:
    branches: [main, develop]

jobs:
  backend-tests:
    name: Backend Tests
    runs-on: ubuntu-latest
    
    services:
      postgres:
        image: postgres:16
        env:
          POSTGRES_USER: test
          POSTGRES_PASSWORD: test
          POSTGRES_DB: test_db
        options: >-
          --health-cmd pg_isready
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
        ports:
          - 5432:5432
      
      redis:
        image: redis:7
        options: >-
          --health-cmd "redis-cli ping"
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
        ports:
          - 6379:6379
    
    steps:
      - name: Checkout
        uses: actions/checkout@v4
      
      - name: Setup Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      
      - name: Cache Cargo
        uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/registry
            ~/.cargo/git
            target
          key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
      
      - name: Run unit tests
        run: |
          cargo test --workspace --lib --no-fail-fast
      
      - name: Run integration tests
        run: |
          cargo test --workspace --test "*_test*" --no-fail-fast
        env:
          DATABASE_URL: postgres://test:test@localhost:5432/test_db
          REDIS_URL: redis://localhost:6379
      
      - name: Generate coverage
        run: |
          cargo install cargo-tarpaulin
          cargo tarpaulin --workspace --out Xml --output-dir ./coverage/
      
      - name: Upload coverage to Codecov
        uses: codecov/codecov-action@v3
        with:
          files: ./coverage/cobertura.xml
          flags: backend

  frontend-tests:
    name: Frontend Tests
    runs-on: ubuntu-latest
    
    steps:
      - name: Checkout
        uses: actions/checkout@v4
      
      - name: Setup Node
        uses: actions/setup-node@v4
        with:
          node-version: '20'
      
      - name: Cache Node
        uses: actions/cache@v3
        with:
          path: |
            frontend/node_modules
            ~/.npm
          key: ${{ runner.os }}-node-${{ hashFiles('frontend/package-lock.json') }}
      
      - name: Install dependencies
        working-directory: ./frontend
        run: npm ci
      
      - name: Run unit tests
        working-directory: ./frontend
        run: npm run test:unit
      
      - name: Run integration tests
        working-directory: ./frontend
        run: npm run test:integration
      
      - name: Generate coverage
        working-directory: ./frontend
        run: npm run test:coverage
      
      - name: Upload coverage to Codecov
        uses: codecov/codecov-action@v3
        with:
          files: ./frontend/coverage/coverage-final.json
          flags: frontend

  e2e-tests:
    name: E2E Tests
    runs-on: ubuntu-latest
    needs: [backend-tests, frontend-tests]
    
    steps:
      - name: Checkout
        uses: actions/checkout@v4
      
      - name: Setup Node
        uses: actions/setup-node@v4
        with:
          node-version: '20'
      
      - name: Install dependencies
        working-directory: ./frontend
        run: npm ci
      
      - name: Install Playwright
        working-directory: ./frontend
        run: npx playwright install --with-deps
      
      - name: Run E2E tests
        working-directory: ./frontend
        run: npm run test:e2e
      
      - name: Upload test results
        if: always()
        uses: actions/upload-artifact@v3
        with:
          name: playwright-report
          path: frontend/playwright-report/
```

---

## 质量门禁

### PR检查规则

```yaml
# .github/workflows/pr-check.yml

name: PR Quality Gate

on:
  pull_request:
    branches: [main, develop]

jobs:
  quality-check:
    name: Quality Check
    runs-on: ubuntu-latest
    
    steps:
      - name: Checkout
        uses: actions/checkout@v4
        with:
          fetch-depth: 0  # 获取完整历史用于覆盖率比较
      
      - name: Check test coverage
        id: coverage
        run: |
          # 运行测试并获取覆盖率
          npm run test:coverage
          
          # 读取覆盖率报告
          COVERAGE=$(cat coverage/coverage-summary.json | jq '.total.lines.pct')
          echo "coverage=${COVERAGE}" >> $GITHUB_OUTPUT
      
      - name: Comment PR with coverage
        uses: py-cov-action/python-coverage-comment-action@v3
        with:
          GITHUB_TOKEN: ${{ github.token }}
          MINIMUM_GREEN: 80
          MINIMUM_ORANGE: 60
```

---

## 测试最佳实践

### 1. AAA模式（Arrange-Act-Assert）

```rust
#[test]
fn test_user_login() {
    // Arrange（准备测试数据）
    let user = create_test_user();
    let login_request = LoginRequest {
        email: user.email,
        password: user.password,
    };

    // Act（执行被测功能）
    let result = auth_service.login(login_request).await;

    // Assert（验证结果）
    assert!(result.is_ok());
    let token = result.unwrap();
    assert!(!token.is_empty());
}
```

### 2. 测试独立性

每个测试应该独立运行，不依赖其他测试的执行顺序或状态。

### 3. 边界条件测试

```rust
#[test]
fn test_pagination_with_various_sizes() {
    // 测试边界情况
    assert_eq!(paginate(0, 10).items, vec![]);
    assert_eq!(paginate(1, 0).items, vec![]);
    assert_eq!(paginate(100, 10).items.len(), 10);
    assert_eq!(paginate(5, 10).items.len(), 5);
}
```

### 4. Mock和Stub

```rust
#[test]
async fn test_external_api_failure_handling() {
    // Mock外部API失败
    let mock_api = MockExternalApi::new();
    mock_api.expect_fetch()
        .returning(|| Err(ApiError::Timeout));

    // 验证错误处理
    let result = service.fetch_data().await;
    assert!(matches!(result, Err(ServiceError::ApiTimeout)));
}
```

### 5. 测试命名规范

```rust
// 良好的测试命名：[function]_[scenario]_[expected_result]
#[test]
fn test_login_with_valid_credentials_returns_token() {}

#[test]
fn test_login_with_invalid_credentials_returns_error() {}

#[test]
fn test_login_with_expired_account_returns_disabled_error() {}
```

---

## 总结

### 关键要点

1. **分阶段提升覆盖率**：从30% → 80%，逐步达成
2. **测试金字塔**：60%单元 + 30%集成 + 10%E2E
3. **自动化优先**：90%的测试自动化
4. **持续集成**：每次提交必须通过所有测试
5. **质量门禁**：PR必须保证覆盖率不下降

### 下一步行动

1. Week 1：配置测试框架和CI/CD
2. Week 2：为核心服务编写单元测试
3. Week 3：添加集成测试
4. Week 4：添加E2E测试
5. 持续：每周提升覆盖率

---

**文档结束**
