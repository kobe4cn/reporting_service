# Phase 0: 基础保障 - 详细设计与工作计划

**阶段编号**: 0  
**持续时间**: 2周 (10个工作日)  
**目标完成度**: 60%  
**负责团队**: 全栈开发团队

---

## 阶段目标

### 主要目标

1. **修复构建系统**：解决所有前端编译错误，确保系统可构建
2. **建立测试框架**：配置完整的测试基础设施和CI/CD流水线
3. **完成API Gateway核心**：实现路由、限流、JWT验证等核心功能
4. **完成Auth Service关键**：实现基础认证流程，确保用户可登录

### 成功标准

- ✅ 前端编译成功，0错误，0警告
- ✅ 测试框架配置完成（后端+前端）
- ✅ CI/CD流水线运行正常（6个Stage全部通过）
- ✅ API Gateway可路由请求，限流工作
- ✅ 用户可通过用户名/密码登录
- ✅ 测试覆盖率 ≥30%

---

## 任务分解

### Task 1: 修复前端编译错误（3天）

#### 1.1 修复类型导出冲突（0.5天）

**问题描述**：
```
src/types/index.ts(18,1): error TS2308: Module './dataset' has already exported a member named 'TableConfig'
src/types/index.ts(21,1): error TS2308: Module './chart' has already exported a member named 'ChartConfig'
src/types/index.ts(21,1): error TS2308: Module './dataset' has already exported a member named 'TableConfig'
src/types/index.ts(27,1): error TS2308: Module './common' has already exported a member named 'SortDirection'
src/types/index.ts(36,1): error TS2308: Module './auth' has already exported a member named 'ResourceType'
```

**根本原因**：多个模块导出相同名称的类型，导致命名冲突

**解决方案**：
```typescript
// frontend/src/types/index.ts

// 修复前：直接重导出导致冲突
export * from './dataset';
export * from './chart';
export * from './common';
export * from './auth';

// 修复后：显式重命名以避免冲突
export type { TableConfig as DatasetTableConfig } from './dataset';
export type { TableConfig as ChartTableConfig } from './chart';
export type { SortDirection as CommonSortDirection } from './common';
export type { ResourceType as AuthResourceType } from './auth';

// 或者在源模块中重命名类型
// frontend/src/types/dataset.ts
export interface DatasetTableConfig { ... }

// frontend/src/types/chart.ts
export interface ChartTableConfig { ... }
```

**验收标准**：
- [ ] 类型导出冲突错误全部解决
- [ ] 现有代码无需修改即可使用
- [ ] 类型导出保持向后兼容

**影响范围**：
- 文件：`frontend/src/types/index.ts`
- 依赖模块：dataset, chart, common, auth

**风险**：
- 中风险：可能影响现有代码的类型导入
- 缓解措施：先修复，然后运行tsc检查所有文件

---

#### 1.2 修复属性缺失错误（0.5天）

**问题描述**：
```
src/stores/dataSourceStore.ts(154,9): error TS2353: Object literal may only specify known properties, and 'config' does not exist in type 'Partial<DataSource>'
src/types/widget.ts(518,3): error TS2741: Property 'type' is missing in type '{ id: string; widgetType: WidgetType; position: Position; size: { width: number; height: number; }; config: WidgetConfig; }' but required in type 'WidgetLayout'
```

**解决方案**：

**问题1：DataSource.config缺失**
```typescript
// frontend/src/types/datasource.ts

// 添加缺失的config属性
export interface DataSource {
  id: string;
  name: string;
  type: DataSourceType;
  connectionConfig: Record<string, any>;
  config?: Record<string, any>;  // 添加此行
  // ... 其他属性
}
```

**问题2：WidgetLayout.type缺失**
```typescript
// frontend/src/types/widget.ts

// 在对象字面量中添加type属性
const widgetLayout: WidgetLayout = {
  id: widget.id,
  type: 'widget',  // 添加此行
  widgetType: widget.type,
  position: widget.position,
  size: widget.size,
  config: widget.config
};
```

**验收标准**：
- [ ] 属性缺失错误全部解决
- [ ] DataSource类型包含config属性
- [ ] WidgetLayout对象包含type属性

**影响范围**：
- 文件：`frontend/src/types/datasource.ts`, `frontend/src/types/widget.ts`
- 依赖：dataSourceStore, widget相关组件

---

#### 1.3 修复类型不匹配错误（0.5天）

**问题描述**：
```
src/stores/dataSourceStore.ts(193,36): error TS2367: This comparison appears to be unintentional because types 'ConnectionStatus' and '"active"' have no overlap
```

**解决方案**：
```typescript
// frontend/src/stores/dataSourceStore.ts

// 错误代码
if (status === 'active') {  // 'active' 是字符串字面量，status是枚举类型
  // ...
}

// 修复后
if (status === ConnectionStatus.Active) {  // 使用枚举值
  // ...
}
// 或者
if (status as string === 'active') {  // 类型断言
  // ...
}
```

**ConnectionStatus枚举定义**：
```typescript
// frontend/src/types/datasource.ts

export enum ConnectionStatus {
  Active = 'active',
  Inactive = 'inactive',
  Error = 'error',
  Connecting = 'connecting'
}
```

**验收标准**：
- [ ] 类型不匹配错误解决
- [ ] 使用正确的枚举值进行比较
- [ ] 代码逻辑保持不变

---

#### 1.4 修复未使用声明错误（0.5天）

**问题描述**：
```
src/stores/dataSourceStore.ts(68,65): error TS6133: 'get' is declared but its value is never read
src/types/dataset.ts(7,32): error TS6196: 'DateGranularity' is declared but never used
src/types/widget.ts(6,15): error TS6196: 'ChartType' is declared but never used
```

**解决方案**：

**问题1：未使用的变量**
```typescript
// frontend/src/stores/dataSourceStore.ts

// 删除未使用的变量
// const { get } = dataSourceService;  // 删除此行

// 或者添加下划线前缀表示有意未使用
const { get: _get } = dataSourceService;
```

**问题2：未使用的导入**
```typescript
// frontend/src/types/dataset.ts

// 删除未使用的导入
// import { DateGranularity } from './common';  // 删除此行

// 或者如果未来会使用，可以注释说明原因
// import { DateGranularity } from './common';  // TODO: 用于时间粒度过滤
```

**验收标准**：
- [ ] 未使用声明错误全部解决
- [ ] 删除或标记未使用的变量和导入
- [ ] 代码整洁，无冗余

---

#### 1.5 修复测试导入错误（1天）

**问题描述**：
```
src/utils/__tests__/format.test.ts(13,3): error TS2305: Module '"../format"' has no exported member 'formatBytes'
src/utils/__tests__/format.test.ts(15,3): error TS2724: '"../format"' has no exported member named 'truncateText'. Did you mean 'truncate'?
src/utils/__tests__/validation.test.ts: 多个未导出的函数引用
```

**解决方案**：

**问题1：format.test.ts**
```typescript
// frontend/src/utils/format.ts

// 确保导出所有测试使用的函数
export const formatBytes = (bytes: number): string => {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
};

export const truncateText = (text: string, maxLength: number): string => {
  if (text.length <= maxLength) return text;
  return text.substring(0, maxLength) + '...';
};
```

```typescript
// frontend/src/utils/__tests__/format.test.ts

// 测试文件保持不变
import { formatBytes, truncateText } from '../format';

describe('format utils', () => {
  test('formatBytes', () => {
    expect(formatBytes(1024)).toBe('1.00 KB');
  });
  
  test('truncateText', () => {
    expect(truncateText('Hello World', 5)).toBe('Hello...');
  });
});
```

**问题2：validation.test.ts**
```typescript
// frontend/src/utils/validation.ts

// 导出所有测试使用的函数
export const isEmail = (email: string): boolean => {
  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  return emailRegex.test(email);
};

export const isUrl = (url: string): boolean => {
  try {
    new URL(url);
    return true;
  } catch {
    return false;
  }
};

export const isPhone = (phone: string): boolean => {
  const phoneRegex = /^[\d\s\-\+\(\)]+$/;
  return phoneRegex.test(phone) && phone.replace(/\D/g, '').length >= 10;
};

export const isEmpty = (value: any): boolean => {
  if (value === null || value === undefined) return true;
  if (typeof value === 'string') return value.trim() === '';
  if (Array.isArray(value)) return value.length === 0;
  if (typeof value === 'object') return Object.keys(value).length === 0;
  return false;
};

export const isValidPassword = (password: string): boolean => {
  // 至少8个字符，包含大小写字母和数字
  const passwordRegex = /^(?=.*[a-z])(?=.*[A-Z])(?=.*\d)[a-zA-Z\d@$!%*?&]{8,}$/;
  return passwordRegex.test(password);
};

export const isValidUsername = (username: string): boolean => {
  // 3-20个字符，字母数字和下划线
  const usernameRegex = /^[a-zA-Z0-9_]{3,20}$/;
  return usernameRegex.test(username);
};

export const isNumber = (value: any): boolean => {
  return typeof value === 'number' && !isNaN(value);
};

export const isInteger = (value: any): boolean => {
  return Number.isInteger(value);
};

export const isPositiveNumber = (value: any): boolean => {
  return isNumber(value) && value > 0;
};

export const isInRange = (value: number, min: number, max: number): boolean => {
  return isNumber(value) && value >= min && value <= max;
};

export const composeValidators = (...validators: any[]) => {
  return (value: any) => {
    for (const validator of validators) {
      const result = validator(value);
      if (result) return result;
    }
    return undefined;
  };
};
```

**验收标准**：
- [ ] 所有测试导入错误解决
- [ ] 所有测试使用的函数都已导出
- [ ] 测试可以正常运行

---

#### 1.6 最终验证（0.5天）

**验证步骤**：
```bash
# 1. 清理构建缓存
cd frontend
rm -rf node_modules/.vite

# 2. 运行类型检查
npm run type-check

# 3. 运行lint
npm run lint

# 4. 运行构建
npm run build

# 5. 验证构建输出
ls -la dist/
```

**验收标准**：
- [ ] 类型检查通过，0错误
- [ ] Lint通过，0错误
- [ ] 构建成功，生成dist目录
- [ ] 无编译警告

---

### Task 2: 建立测试框架（3天）

#### 2.1 配置后端测试框架（1天）

**依赖添加**：
```toml
# backend/shared/common/Cargo.toml

[dev-dependencies]
# 单元测试框架
tokio-test = "0.4"

# Mock框架
mockall = "0.12"

# 属性测试
proptest = "1.4"

# 基准测试
criterion = "0.5"
```

**测试目录结构**：
```
backend/
├── api-gateway/
│   └── src/
│       └── __tests__/
│           ├── mod.rs
│           ├── auth_test.rs
│           └── routing_test.rs
├── auth-service/
│   └── src/
│       └── __tests__/
│           ├── mod.rs
│           ├── auth_test.rs
│           └── jwt_test.rs
├── shared/
│   └── common/
│       └── __tests__/
│           ├── mod.rs
│           └── error_test.rs
```

**测试配置文件**：
```toml
# backend/.cargo/config.toml

[profile.dev]
opt-level = 0

[profile.test]
opt-level = 0

[profile.bench]
debug = true
```

**示例测试代码**：
```rust
// backend/auth-service/src/__tests__/auth_test.rs

use auth_service::services::AuthService;
use mockall::predicate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_user_registration_success() {
        // Arrange
        let auth_service = AuthService::new().await;
        let email = "test@example.com";
        let password = "SecurePass123!";

        // Act
        let result = auth_service
            .register(email.to_string(), password.to_string())
            .await;

        // Assert
        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.email, email);
    }

    #[tokio::test]
    async fn test_user_login_success() {
        // Arrange
        let auth_service = AuthService::new().await;
        let email = "test@example.com";
        let password = "SecurePass123!";
        auth_service.register(email.to_string(), password.to_string()).await.unwrap();

        // Act
        let result = auth_service.login(email.to_string(), password.to_string()).await;

        // Assert
        assert!(result.is_ok());
        let token = result.unwrap();
        assert!(!token.access_token.is_empty());
    }

    #[tokio::test]
    async fn test_user_login_invalid_password() {
        // Arrange
        let auth_service = AuthService::new().await;
        let email = "test@example.com";
        let password = "SecurePass123!";
        auth_service.register(email.to_string(), password.to_string()).await.unwrap();

        // Act
        let result = auth_service
            .login(email.to_string(), "WrongPassword123!".to_string())
            .await;

        // Assert
        assert!(result.is_err());
    }
}
```

**验收标准**：
- [ ] 测试框架配置完成
- [ ] 测试目录结构创建
- [ ] 示例测试可运行
- [ ] 覆盖率工具配置完成

---

#### 2.2 配置前端测试框架（1天）

**依赖添加**：
```json
{
  "devDependencies": {
    "vitest": "^1.0.0",
    "@testing-library/react": "^14.0.0",
    "@testing-library/jest-dom": "^6.1.4",
    "@testing-library/user-event": "^14.5.1",
    "msw": "^2.0.0",
    "@playwright/test": "^1.40.0",
    "@vitest/coverage-v8": "^1.0.0"
  }
}
```

**Vite配置**：
```typescript
// frontend/vitest.config.ts

import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';
import path from 'path';

export default defineConfig({
  plugins: [react()],
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: ['./src/test/setup.ts'],
    coverage: {
      provider: 'v8',
      reporter: ['text', 'json', 'html'],
      exclude: [
        'node_modules/',
        'src/test/',
        '**/*.d.ts',
        '**/*.config.*',
        '**/mockData',
        '**/__tests__/**'
      ],
      lines: 80,
      functions: 80,
      branches: 80,
      statements: 80
    }
  },
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src')
    }
  }
});
```

**测试设置文件**：
```typescript
// frontend/src/test/setup.ts

import '@testing-library/jest-dom';
import { cleanup } from '@testing-library/react';
import { afterEach } from 'vitest';

// 每个测试后清理
afterEach(() => {
  cleanup();
});

// Mock window.matchMedia
Object.defineProperty(window, 'matchMedia', {
  writable: true,
  value: (query: string) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: () => {},
    removeListener: () => {},
    addEventListener: () => {},
    removeEventListener: () => {},
    dispatchEvent: () => {},
  }),
});

// Mock IntersectionObserver
class IntersectionObserver {
  observe() {}
  disconnect() {}
  unobserve() {}
}

Object.defineProperty(window, 'IntersectionObserver', {
  writable: true,
  configurable: true,
  value: IntersectionObserver,
});
```

**示例测试代码**：
```typescript
// frontend/src/components/dashboard/__tests__/DashboardEditor.test.tsx

import { describe, it, expect, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import DashboardEditor from '../DashboardEditor';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';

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
    renderWithQueryClient(<DashboardEditor />);
    expect(screen.getByText('Dashboard Editor')).toBeInTheDocument();
  });

  it('should add widget when clicking add button', async () => {
    renderWithQueryClient(<DashboardEditor />);
    
    const addButton = screen.getByText('Add Widget');
    fireEvent.click(addButton);

    await waitFor(() => {
      expect(screen.getByText('Bar Chart')).toBeInTheDocument();
    });
  });

  it('should save dashboard when clicking save button', async () => {
    renderWithQueryClient(<DashboardEditor />);
    
    const saveButton = screen.getByText('Save');
    fireEvent.click(saveButton);

    await waitFor(() => {
      expect(screen.getByText('Dashboard saved successfully')).toBeInTheDocument();
    });
  });
});
```

**验收标准**：
- [ ] Vitest配置完成
- [ ] 测试设置文件创建
- [ ] 覆盖率工具配置完成
- [ ] 示例测试可运行
- [ ] 覆盖率报告可生成

---

#### 2.3 配置CI/CD流水线（1天）

**GitHub Actions配置**：
```yaml
# .github/workflows/ci.yml

name: CI/CD Pipeline

on:
  push:
    branches: [main, develop]
  pull_request:
    branches: [main, develop]

env:
  CARGO_TERM_COLOR: always
  RUSTFLAGS: -Dwarnings
  NODE_VERSION: '20'

jobs:
  code-quality:
    name: Code Quality
    runs-on: ubuntu-latest
    steps:
      - name: Checkout
        uses: actions/checkout@v4

      - name: Setup Rust
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      - name: Setup Node
        uses: actions/setup-node@v4
        with:
          node-version: ${{ env.NODE_VERSION }}

      - name: Cache Cargo
        uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/registry
            ~/.cargo/git
            target
          key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}

      - name: Cache Node
        uses: actions/cache@v3
        with:
          path: |
            frontend/node_modules
            ~/.npm
          key: ${{ runner.os }}-node-${{ hashFiles('frontend/package-lock.json') }}

      - name: Install frontend dependencies
        working-directory: ./frontend
        run: npm ci

      - name: Rust format check
        run: |
          cargo fmt --all -- --check

      - name: Rust clippy
        run: |
          cargo clippy --all-targets --all-features -- -D warnings

      - name: TypeScript type check
        working-directory: ./frontend
        run: npm run type-check

      - name: ESLint
        working-directory: ./frontend
        run: npm run lint

      - name: Security audit
        run: |
          cargo audit
          cd frontend && npm audit

  unit-tests:
    name: Unit Tests
    runs-on: ubuntu-latest
    needs: code-quality
    steps:
      - name: Checkout
        uses: actions/checkout@v4

      - name: Setup Rust
        uses: dtolnay/rust-toolchain@stable

      - name: Setup Node
        uses: actions/setup-node@v4
        with:
          node-version: ${{ env.NODE_VERSION }}

      - name: Cache
        uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/registry
            ~/.cargo/git
            target
            frontend/node_modules
          key: ${{ runner.os }}-build-${{ hashFiles('**/Cargo.lock', 'frontend/package-lock.json') }}

      - name: Install dependencies
        working-directory: ./frontend
        run: npm ci

      - name: Run backend unit tests
        run: |
          cargo test --workspace --lib

      - name: Run frontend unit tests
        working-directory: ./frontend
        run: npm run test:unit

      - name: Generate coverage report
        working-directory: ./frontend
        run: npm run test:coverage

      - name: Upload coverage to Codecov
        uses: codecov/codecov-action@v3
        with:
          files: ./frontend/coverage/coverage-final.json
          flags: unittests

  integration-tests:
    name: Integration Tests
    runs-on: ubuntu-latest
    needs: code-quality
    services:
      postgres:
        image: postgres:16
        env:
          POSTGRES_USER: test_user
          POSTGRES_PASSWORD: test_password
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

      - name: Setup Node
        uses: actions/setup-node@v4
        with:
          node-version: ${{ env.NODE_VERSION }}

      - name: Cache
        uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/registry
            ~/.cargo/git
            target
            frontend/node_modules
          key: ${{ runner.os }}-build-${{ hashFiles('**/Cargo.lock', 'frontend/package-lock.json') }}

      - name: Install dependencies
        working-directory: ./frontend
        run: npm ci

      - name: Run database migrations
        run: |
          cd backend/migrations
          DATABASE_URL=postgres://test_user:test_password@localhost:5432/test_db cargo run

      - name: Run backend integration tests
        run: |
          cargo test --workspace --test "*_test*" --features integration

      - name: Run frontend integration tests
        working-directory: ./frontend
        run: npm run test:integration

  e2e-tests:
    name: E2E Tests
    runs-on: ubuntu-latest
    needs: integration-tests
    steps:
      - name: Checkout
        uses: actions/checkout@v4

      - name: Setup Node
        uses: actions/setup-node@v4
        with:
          node-version: ${{ env.NODE_VERSION }}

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

  build:
    name: Build
    runs-on: ubuntu-latest
    needs: [unit-tests, integration-tests]
    steps:
      - name: Checkout
        uses: actions/checkout@v4

      - name: Setup Rust
        uses: dtolnay/rust-toolchain@stable

      - name: Setup Node
        uses: actions/setup-node@v4
        with:
          node-version: ${{ env.NODE_VERSION }}

      - name: Cache
        uses: actions/cache@v3
        with:
          path: |
            ~/.cargo/registry
            ~/.cargo/git
            target
            frontend/node_modules
          key: ${{ runner.os }}-build-${{ hashFiles('**/Cargo.lock', 'frontend/package-lock.json') }}

      - name: Build backend
        run: |
          cargo build --workspace --release

      - name: Build frontend
        working-directory: ./frontend
        run: npm run build

      - name: Upload build artifacts
        uses: actions/upload-artifact@v3
        with:
          name: build-artifacts
          path: |
            target/release/
            frontend/dist/
```

**验收标准**：
- [ ] CI/CD流水线配置完成
- [ ] 所有6个Stage配置正确
- [ ] 质量门禁设置正确
- [ ] 流水线可正常运行
- [ ] 覆盖率报告可生成

---

### Task 3: 完成API Gateway核心功能（2天）

#### 3.1 实现路由转发（0.5天）

**设计**：
```rust
// backend/api-gateway/src/router.rs

use axum::{
    routing::get,
    Router,
    http::Method,
};

use tower_http::cors::CorsLayer;

pub fn create_router() -> Router {
    Router::new()
        // Auth Service routes
        .route("/api/v1/auth/register", axum::routing::post().proxy_to_auth_service())
        .route("/api/v1/auth/login", axum::routing::post().proxy_to_auth_service())
        .route("/api/v1/auth/logout", axum::routing::post().proxy_to_auth_service())
        .route("/api/v1/auth/refresh", axum::routing::post().proxy_to_auth_service())
        
        // Tenant Service routes
        .route("/api/v1/tenants", axum::routing::get().proxy_to_tenant_service())
        .route("/api/v1/tenants/:id", axum::routing::get().proxy_to_tenant_service())
        .route("/api/v1/tenants", axum::routing::post().proxy_to_tenant_service())
        
        // Data Source Service routes
        .route("/api/v1/datasources", axum::routing::get().proxy_to_datasource_service())
        .route("/api/v1/datasources", axum::routing::post().proxy_to_datasource_service())
        .route("/api/v1/datasources/:id", axum::routing::get().proxy_to_datasource_service())
        
        // ... 其他服务路由
        .layer(CorsLayer::permissive())
}

// 路由代理中间件
async fn proxy_request(
    service_url: String,
    req: axum::extract::Request,
) -> Result<axum::response::Response, Error> {
    // 转发请求到目标服务
    let client = reqwest::Client::new();
    let url = format!("{}{}", service_url, req.uri().path());
    
    let response = client
        .request(req.method().clone(), url)
        .headers(req.headers().clone())
        .body(axum::body::Body::from(req.into_body()))
        .send()
        .await?;
    
    // 转换响应
    Ok(axum::response::Response::builder()
        .status(response.status())
        .body(axum::body::Body::from(response.bytes().await?))?)
}
```

**验收标准**：
- [ ] 路由转发功能实现
- [ ] 所有微服务路由配置完成
- [ ] 请求可正确转发到目标服务
- [ ] 响应正确返回

---

#### 3.2 实现请求限流（0.5天）

**设计**：
```rust
// backend/api-gateway/src/middleware/rate_limit.rs

use axum::{
    extract::State,
    http::StatusCode,
    response::Response,
};
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use tower_governor::{Governor, GovernorConfigBuilder};

// 限流配置
#[derive(Clone)]
pub struct RateLimiter {
    // 使用Redis存储限流计数
    redis_client: Arc<redis::Client>,
    // 默认限流配置：每分钟100个请求
    default_limit: u32,
    default_window: u64,
}

impl RateLimiter {
    pub fn new(redis_client: Arc<redis::Client>) -> Self {
        Self {
            redis_client,
            default_limit: 100,
            default_window: 60,
        }
    }
    
    pub async fn check_rate_limit(
        &self,
        key: String,
    ) -> Result<bool, Error> {
        // 获取当前计数
        let mut conn = self.redis_client.get_multiplexed_async_connection().await?;
        let count_key = format!("rate_limit:{}", key);
        
        let count: u32 = redis::cmd("GET")
            .arg(&count_key)
            .query_async(&mut conn)
            .await
            .unwrap_or(0);
        
        // 检查是否超过限制
        if count >= self.default_limit {
            return Ok(false);
        }
        
        // 增加计数
        if count == 0 {
            // 首次请求，设置过期时间
            redis::cmd("SETEX")
                .arg(&count_key)
                .arg(self.default_window)
                .arg(1)
                .query_async(&mut conn)
                .await?;
        } else {
            // 增加计数
            redis::cmd("INCR")
                .arg(&count_key)
                .query_async(&mut conn)
                .await?;
        }
        
        Ok(true)
    }
}

// Axum中间件
pub fn rate_limit_middleware() -> impl Fn(axum::extract::Request, axum::next::Next) -> impl Future<Output = Response> {
    move |req: axum::extract::Request, next: axum::next::Next| async move {
        // 提取限流key（可以是IP、用户ID等）
        let key = extract_rate_limit_key(&req);
        
        // 检查限流
        let state = req.app_data::<Arc<RateLimiter>>().unwrap();
        match state.check_rate_limit(key).await {
            Ok(true) => {
                // 未超过限制，继续处理
                next.run(req).await
            }
            Ok(false) => {
                // 超过限制，返回429
                Response::builder()
                    .status(StatusCode::TOO_MANY_REQUESTS)
                    .body(axum::body::Body::from("Rate limit exceeded"))
                    .unwrap()
            }
            Err(e) => {
                // 错误情况，允许通过（fail open）
                tracing::error!("Rate limit check failed: {:?}", e);
                next.run(req).await
            }
        }
    }
}

fn extract_rate_limit_key(req: &axum::extract::Request) -> String {
    // 优先使用用户ID
    if let Some(user_id) = extract_user_id(req) {
        return format!("user:{}", user_id);
    }
    
    // 其次使用IP地址
    if let Some(ip) = extract_ip(req) {
        return format!("ip:{}", ip);
    }
    
    // 默认使用会话ID
    "unknown".to_string()
}
```

**验收标准**：
- [ ] 限流功能实现
- [ ] 支持用户级别限流
- [ ] 支持IP级别限流
- [ ] 超过限制返回429状态码
- [ ] 限流计数器有TTL

---

#### 3.3 实现JWT验证中间件（0.5天）

**设计**：
```rust
// backend/api-gateway/src/middleware/auth.rs

use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, Validation, DecodingKey};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,  // 用户ID
    pub tenant_id: String,
    pub exp: usize,
    pub iat: usize,
}

pub async fn jwt_auth_middleware(
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // 提取Authorization header
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    // 解析Bearer token
    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    // 验证JWT
    let claims = decode_jwt(token)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // 将claims添加到请求扩展
    let mut req = req;
    req.extensions_mut().insert(claims);
    
    // 继续处理请求
    Ok(next.run(req).await)
}

fn decode_jwt(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    // TODO: 从配置获取secret
    let secret = "your-secret-key-here";
    let decoding_key = DecodingKey::from_secret(secret.as_ref());
    
    let token_data = decode::<Claims>(
        token,
        &decoding_key,
        &Validation::default(),
    )?;
    
    Ok(token_data.claims)
}

// 可选：某些路由跳过JWT验证
pub fn optional_jwt_auth() -> impl Fn(Request, Next) -> impl Future<Output = Response> {
    |req: Request, next: Next| async move {
        if let Ok(response) = jwt_auth_middleware(req, next).await {
            response
        } else {
            // 验证失败，继续处理（匿名访问）
            next.run(req).await
        }
    }
}
```

**验收标准**：
- [ ] JWT验证功能实现
- [ ] 无效token返回401
- [ ] 有效token允许访问
- [ ] claims正确提取并存储
- [ ] 支持跳过验证的中间件

---

#### 3.4 实现CORS配置（0.5天）

**设计**：
```rust
// backend/api-gateway/src/middleware/cors.rs

use axum::{
    Router,
    http::{
        header::{
            ACCESS_CONTROL_ALLOW_ORIGIN,
            ACCESS_CONTROL_ALLOW_METHODS,
            ACCESS_CONTROL_ALLOW_HEADERS,
            ACCESS_CONTROL_ALLOW_CREDENTIALS,
        },
        Method,
    },
};
use tower_http::cors::{CorsLayer, Any};

pub fn create_cors_layer() -> CorsLayer {
    // 从环境变量读取允许的域名
    let allowed_origins = std::env::var("ALLOWED_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:3000,http://localhost:5173".to_string());
    
    let origins: Vec<&str> = allowed_origins.split(',').collect();
    
    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
        .allow_headers(Any)
        .allow_credentials(true)
        .expose_headers([
            ACCESS_CONTROL_ALLOW_ORIGIN,
            ACCESS_CONTROL_ALLOW_METHODS,
            ACCESS_CONTROL_ALLOW_HEADERS,
        ])
}

pub fn create_router() -> Router {
    Router::new()
        // ... 路由配置
        .layer(create_cors_layer())
}
```

**验收标准**：
- [ ] CORS功能实现
- [ ] 支持配置允许的域名
- [ ] 支持预检请求（OPTIONS）
- [ ] 支持credentials
- [ ] 响应头正确设置

---

### Task 4: 完成Auth Service关键功能（2天）

#### 4.1 实现用户注册（0.5天）

**设计**：
```rust
// backend/auth-service/src/handlers.rs

use axum::{
    extract::State,
    response::Json,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub username: String,
}

#[derive(Debug, Serialize)]
pub struct RegisterResponse {
    pub user_id: String,
    pub email: String,
    pub username: String,
}

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<RegisterResponse>, AppError> {
    // 验证输入
    validate_email(&req.email)?;
    validate_password(&req.password)?;
    
    // 检查邮箱是否已注册
    if state.db.user_exists_by_email(&req.email).await? {
        return Err(AppError::EmailAlreadyExists);
    }
    
    // 检查用户名是否已注册
    if state.db.user_exists_by_username(&req.username).await? {
        return Err(AppError::UsernameAlreadyExists);
    }
    
    // 密码哈希
    let password_hash = hash_password(&req.password)?;
    
    // 创建用户
    let user = state.db.create_user(CreateUser {
        email: req.email.clone(),
        password_hash,
        username: req.username.clone(),
    }).await?;
    
    // 返回用户信息
    Ok(Json(RegisterResponse {
        user_id: user.id,
        email: user.email,
        username: user.username,
    }))
}

fn validate_email(email: &str) -> Result<(), AppError> {
    let email_regex = regex::Regex::new(r"^[^\s@]+@[^\s@]+\.[^\s@]+$")?;
    if !email_regex.is_match(email) {
        return Err(AppError::InvalidEmail);
    }
    Ok(())
}

fn validate_password(password: &str) -> Result<(), AppError> {
    // 至少8个字符，包含大小写字母和数字
    let password_regex = regex::Regex::new(r"^(?=.*[a-z])(?=.*[A-Z])(?=.*\d)[a-zA-Z\d@$!%*?&]{8,}$")?;
    if !password_regex.is_match(password) {
        return Err(AppError::WeakPassword);
    }
    Ok(())
}

fn hash_password(password: &str) -> Result<String, AppError> {
    let cost = argon2::Cost::new(12)?;
    let salt = argon2::password_hash::SaltString::generate(&mut rand::rngs::OsRng);
    
    let password_hash = argon2::password_hash::Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| AppError::PasswordHashError(e.to_string()))?;
    
    Ok(password_hash.to_string())
}
```

**验收标准**：
- [ ] 用户注册功能实现
- [ ] 邮箱验证逻辑正确
- [ ] 密码强度验证正确
- [ ] 密码正确哈希存储
- [ ] 重复注册返回错误

---

#### 4.2 实现用户登录（0.5天）

**设计**：
```rust
// backend/auth-service/src/handlers.rs

use axum::{
    extract::State,
    response::Json,
    http::StatusCode,
};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub user: UserInfo,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: String,
    pub email: String,
    pub username: String,
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    // 查找用户
    let user = state.db
        .find_user_by_email(&req.email)
        .await?
        .ok_or(AppError::InvalidCredentials)?;
    
    // 验证密码
    let is_valid = verify_password(&req.password, &user.password_hash)?;
    if !is_valid {
        return Err(AppError::InvalidCredentials);
    }
    
    // 检查账号状态
    if !user.is_active {
        return Err(AppError::AccountDisabled);
    }
    
    // 生成JWT token
    let (access_token, expires_in) = generate_access_token(&user)?;
    let refresh_token = generate_refresh_token(&user)?;
    
    // 保存refresh token
    state.db.save_refresh_token(SaveRefreshToken {
        token: refresh_token.clone(),
        user_id: user.id.clone(),
        expires_at: chrono::Utc::now() + chrono::Duration::days(7),
    }).await?;
    
    // 返回token和用户信息
    Ok(Json(LoginResponse {
        access_token,
        refresh_token,
        expires_in,
        user: UserInfo {
            id: user.id,
            email: user.email,
            username: user.username,
        },
    }))
}

fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    let parsed_hash = argon2::PasswordHash::new(hash)
        .map_err(|e| AppError::PasswordHashError(e.to_string()))?;
    
    argon2::Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .map(|_| true)
        .map_err(|_| Ok(false))
}

fn generate_access_token(user: &User) -> Result<(String, i64), AppError> {
    let now = chrono::Utc::now();
    let expires_at = now + chrono::Duration::hours(1);
    
    let claims = Claims {
        sub: user.id.clone(),
        tenant_id: user.tenant_id.clone(),
        exp: expires_at.timestamp() as usize,
        iat: now.timestamp() as usize,
    };
    
    let secret = std::env::var("JWT_SECRET")?;
    let encoding_key = jsonwebtoken::EncodingKey::from_secret(secret.as_ref());
    
    let token = jsonwebtoken::encode(&jsonwebtoken::Header::default(), &claims, &encoding_key)?;
    
    Ok((token, (expires_at - now).num_seconds()))
}

fn generate_refresh_token(user: &User) -> Result<String, AppError> {
    let token = uuid::Uuid::new_v4().to_string();
    // TODO: 实现更安全的refresh token生成
    Ok(token)
}
```

**验收标准**：
- [ ] 用户登录功能实现
- [ ] 密码验证正确
- [ ] JWT token正确生成
- [ ] Refresh token正确生成并保存
- [ ] 过期时间正确设置

---

#### 4.3 实现Token刷新（0.5天）

**设计**：
```rust
// backend/auth-service/src/handlers.rs

#[derive(Debug, Deserialize)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

pub async fn refresh_token(
    State(state): State<AppState>,
    Json(req): Json<RefreshTokenRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    // 验证refresh token
    let refresh_token_record = state.db
        .find_refresh_token(&req.refresh_token)
        .await?
        .ok_or(AppError::InvalidRefreshToken)?;
    
    // 检查是否过期
    if refresh_token_record.expires_at < chrono::Utc::now() {
        return Err(AppError::RefreshTokenExpired);
    }
    
    // 查找用户
    let user = state.db
        .find_user_by_id(&refresh_token_record.user_id)
        .await?
        .ok_or(AppError::UserNotFound)?;
    
    // 生成新的access token
    let (access_token, expires_in) = generate_access_token(&user)?;
    
    // 可选：刷新refresh token
    let new_refresh_token = generate_refresh_token(&user)?;
    state.db.save_refresh_token(SaveRefreshToken {
        token: new_refresh_token.clone(),
        user_id: user.id.clone(),
        expires_at: chrono::Utc::now() + chrono::Duration::days(7),
    }).await?;
    
    // 删除旧的refresh token
    state.db.delete_refresh_token(&req.refresh_token).await?;
    
    Ok(Json(TokenResponse {
        access_token,
        refresh_token: new_refresh_token,
        expires_in,
    }))
}
```

**验收标准**：
- [ ] Token刷新功能实现
- [ ] Refresh token验证正确
- [ ] 过期检查正确
- [ ] 新token正确生成
- [ ] 旧token正确删除

---

#### 4.4 实现登出（0.5天）

**设计**：
```rust
// backend/auth-service/src/handlers.rs

pub async fn logout(
    State(state): State<AppState>,
    claims: Claims,  // 从JWT中间件获取
) -> Result<StatusCode, AppError> {
    // TODO: 实现token黑名单机制
    // 目前简单返回成功
    
    // 可选：删除用户的所有refresh token
    state.db.delete_user_refresh_tokens(&claims.sub).await?;
    
    Ok(StatusCode::NO_CONTENT)
}
```

**验收标准**：
- [ ] 登出功能实现
- [ ] Refresh token正确删除
- [ ] 返回204状态码

---

## 交付物清单

### 代码交付物

- [ ] 前端编译修复：所有类型错误已修复
- [ ] 测试框架：后端和前端测试框架已配置
- [ ] CI/CD流水线：6个Stage配置完成
- [ ] API Gateway：路由、限流、JWT验证、CORS已实现
- [ ] Auth Service：注册、登录、刷新、登出已实现

### 文档交付物

- [ ] 测试指南：如何编写和运行测试
- [ ] CI/CD指南：流水线使用说明
- [ ] API文档：Auth Service API文档

### 质量交付物

- [ ] 测试覆盖率报告：≥30%
- [ ] 编译日志：0错误
- [ ] CI/CD运行记录：全部通过

---

## 风险与缓解

### 风险识别

| 风险ID | 风险描述 | 概率 | 影响 | 缓解措施 |
|--------|---------|------|------|---------|
| P0-R001 | 前端编译错误修复影响现有代码 | 中 | 中 | 先修复小范围，验证后再推广 |
| P0-R002 | 测试框架配置复杂 | 低 | 低 | 参考最佳实践，逐步配置 |
| P0-R003 | CI/CD流水线配置问题 | 中 | 中 | 先在本地测试，再提交 |
| P0-R004 | API Gateway限流配置不当 | 低 | 中 | 从保守配置开始，逐步调整 |
| P0-R005 | Auth Service安全性问题 | 低 | 高 | 代码审查，安全审计 |

### 应急预案

**如果编译错误修复困难**：
- 预留额外1天时间
- 临时禁用某些严格检查
- 寻求团队支持

**如果测试框架配置失败**：
- 使用更简单的配置
- 参考官方文档和示例
- 暂时使用单元测试为主

**如果CI/CD流水线无法通过**：
- 逐个Stage排查问题
- 临时禁用有问题的Stage
- 分阶段配置

---

## 时间表

### Week 1（Day 1-5）

| Day | 任务 | 负责人 | 预期输出 |
|-----|------|--------|---------|
| Day 1 | 修复类型导出冲突 | Frontend Engineer 1 | 冲突错误解决 |
| Day 1 | 修复属性缺失 | Frontend Engineer 1 | 属性错误解决 |
| Day 2 | 修复类型不匹配 | Frontend Engineer 1 | 不匹配错误解决 |
| Day 2 | 修复未使用声明 | Frontend Engineer 1 | 未使用错误解决 |
| Day 3 | 修复测试导入错误 | Frontend Engineer 1 | 导入错误解决 |
| Day 3 | 配置后端测试框架 | Backend Engineer 1 | 后端测试可用 |
| Day 4 | 配置前端测试框架 | Frontend Engineer 2 | 前端测试可用 |
| Day 4 | 配置CI/CD流水线 | DevOps Engineer | 流水线可运行 |
| Day 5 | 验证构建和测试 | QA Engineer | 构建测试通过 |
| Day 5 | 生成覆盖率报告 | QA Engineer | 报告生成 |

### Week 2（Day 6-10）

| Day | 任务 | 负责人 | 预期输出 |
|-----|------|--------|---------|
| Day 6 | 实现API Gateway路由转发 | Backend Engineer 1 | 路由功能可用 |
| Day 6 | 实现请求限流 | Backend Engineer 1 | 限流功能可用 |
| Day 7 | 实现JWT验证中间件 | Backend Engineer 1 | JWT验证可用 |
| Day 7 | 实现CORS配置 | Backend Engineer 1 | CORS配置完成 |
| Day 8 | 实现用户注册 | Backend Engineer 2 | 注册功能可用 |
| Day 8 | 实现用户登录 | Backend Engineer 2 | 登录功能可用 |
| Day 9 | 实现Token刷新 | Backend Engineer 2 | 刷新功能可用 |
| Day 9 | 实现登出 | Backend Engineer 2 | 登出功能可用 |
| Day 10 | 集成测试和文档 | QA Engineer | 测试和文档完成 |
| Day 10 | Phase 0验收 | PM | 验收通过 |

---

## 验收流程

### 内部验收（Day 10上午）

**检查项**：
1. **代码审查**：所有代码经过审查
2. **测试覆盖**：测试覆盖率≥30%
3. **编译验证**：前端和后端编译通过
4. **CI/CD验证**：流水线全部通过
5. **功能测试**：所有功能正常工作

**验收人员**：Tech Leads, QA Lead

### 外部验收（Day 10下午）

**演示内容**：
1. 用户注册流程
2. 用户登录流程
3. Token刷新流程
4. API Gateway限流演示
5. CI/CD流水线演示

**验收人员**：PM, Product Team, Stakeholders

---

## Phase 0总结

### 完成的工作

1. **构建系统**：所有编译错误已修复，系统可正常构建
2. **测试框架**：完整的测试基础设施已建立
3. **CI/CD**：自动化流水线已配置并运行正常
4. **API Gateway**：核心功能已实现（路由、限流、JWT验证、CORS）
5. **Auth Service**：关键功能已实现（注册、登录、刷新、登出）

### 达成的目标

- ✅ 前端编译成功，0错误
- ✅ 测试框架配置完成
- ✅ CI/CD流水线运行正常
- ✅ API Gateway可用
- ✅ 用户可通过用户名/密码登录
- ✅ 测试覆盖率 ≥30%

### 为下一阶段奠定基础

Phase 0的完成为Phase 1（核心能力）奠定了坚实基础：
- 稳定的构建系统
- 完善的测试框架
- 自动化的CI/CD
- 可用的认证服务
- 正常工作的API Gateway

---

**文档结束**
