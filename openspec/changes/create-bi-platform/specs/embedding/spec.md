# Embedding Capability

嵌入式分析能力，支持将仪表板和报表嵌入到第三方应用。

## ADDED Requirements

### Requirement: Embed Token
系统 SHALL 提供安全的嵌入令牌机制。

#### Scenario: Generate embed token
- **WHEN** 应用请求嵌入令牌
- **THEN** 系统验证应用凭证
- **AND** 生成包含权限和过期时间的令牌
- **AND** 令牌签名防止篡改

#### Scenario: Token validation
- **WHEN** 嵌入组件使用令牌访问
- **THEN** 系统验证令牌有效性
- **AND** 检查令牌是否过期
- **AND** 验证令牌权限范围

#### Scenario: Token refresh
- **WHEN** 令牌即将过期
- **THEN** 系统支持刷新令牌
- **AND** 不中断用户会话

#### Scenario: Token revocation
- **WHEN** 管理员撤销令牌
- **THEN** 系统立即使令牌失效
- **AND** 使用该令牌的嵌入会话终止

### Requirement: Embed Authentication
系统 SHALL 支持多种嵌入认证方式。

#### Scenario: App owns data
- **WHEN** 应用使用服务账户认证
- **THEN** 系统以应用身份访问数据
- **AND** 应用可代表任意用户查询

#### Scenario: User owns data
- **WHEN** 应用传递用户身份
- **THEN** 系统应用用户权限和 RLS
- **AND** 用户只能访问授权数据

#### Scenario: Anonymous access
- **WHEN** 嵌入配置为匿名访问
- **THEN** 系统允许无认证查看
- **AND** 只能访问公开发布的内容

### Requirement: Embed SDK
系统 SHALL 提供前端 SDK 用于嵌入集成。

#### Scenario: JavaScript SDK
- **WHEN** 开发者引入 JavaScript SDK
- **THEN** SDK 提供初始化和渲染方法
- **AND** 支持配置嵌入选项

#### Scenario: React components
- **WHEN** 开发者使用 React 应用
- **THEN** SDK 提供 React 组件封装
- **AND** 支持 Props 配置和 Hooks

#### Scenario: Dashboard embedding
- **WHEN** 开发者嵌入仪表板
- **THEN** SDK 渲染完整仪表板
- **AND** 支持配置显示/隐藏元素

#### Scenario: Single chart embedding
- **WHEN** 开发者嵌入单个图表
- **THEN** SDK 仅渲染指定图表
- **AND** 支持自定义尺寸和样式

### Requirement: Embed Customization
系统 SHALL 支持嵌入内容的定制化。

#### Scenario: White-label branding
- **WHEN** 租户配置白标设置
- **THEN** 嵌入内容隐藏平台品牌
- **AND** 显示租户自定义 Logo 和颜色

#### Scenario: Hide UI elements
- **WHEN** 开发者配置隐藏选项
- **THEN** 系统支持隐藏工具栏、过滤器、导出按钮
- **AND** 只显示必要的交互元素

#### Scenario: Custom CSS
- **WHEN** 开发者注入自定义 CSS
- **THEN** 系统应用自定义样式
- **AND** 不影响功能和交互

#### Scenario: Locale customization
- **WHEN** 开发者指定语言环境
- **THEN** 嵌入内容使用指定语言
- **AND** 数字和日期格式本地化

### Requirement: Embed Interaction
系统 SHALL 支持嵌入组件与宿主应用的交互。

#### Scenario: Event emission
- **WHEN** 用户在嵌入组件中交互
- **THEN** SDK 发送事件到宿主应用
- **AND** 事件包含交互详情（点击的数据点等）

#### Scenario: Event subscription
- **WHEN** 宿主应用订阅事件
- **THEN** SDK 在对应事件发生时回调
- **AND** 支持订阅过滤器变更、选择变更等事件

#### Scenario: External filter control
- **WHEN** 宿主应用调用 SDK 方法设置过滤器
- **THEN** 嵌入组件应用过滤条件
- **AND** 图表自动刷新

#### Scenario: Navigation integration
- **WHEN** 用户在嵌入组件中点击链接
- **THEN** SDK 通知宿主应用
- **AND** 宿主应用可自定义导航行为

### Requirement: Embed API
系统 SHALL 提供 REST API 用于嵌入管理。

#### Scenario: List embeddable resources
- **WHEN** 应用请求可嵌入资源列表
- **THEN** 系统返回有嵌入权限的仪表板和报表
- **AND** 包含资源 ID 和元数据

#### Scenario: Get embed configuration
- **WHEN** 应用获取嵌入配置
- **THEN** 系统返回资源的嵌入设置
- **AND** 包含允许的交互和定制选项

#### Scenario: Export via API
- **WHEN** 应用通过 API 请求导出
- **THEN** 系统异步生成导出文件
- **AND** 返回下载 URL

### Requirement: Embed Security
系统 SHALL 确保嵌入功能的安全性。

#### Scenario: Domain whitelist
- **WHEN** 管理员配置允许嵌入的域名
- **THEN** 系统只允许白名单域名嵌入
- **AND** 非白名单域名请求被拒绝

#### Scenario: Rate limiting
- **WHEN** 嵌入请求过于频繁
- **THEN** 系统应用速率限制
- **AND** 返回 429 错误

#### Scenario: Audit embed access
- **WHEN** 嵌入内容被访问
- **THEN** 系统记录访问日志
- **AND** 包含来源域名、用户信息、访问时间

### Requirement: Embed Analytics
系统 SHALL 提供嵌入使用分析。

#### Scenario: Usage metrics
- **WHEN** 管理员查看嵌入分析
- **THEN** 系统显示嵌入访问次数、唯一用户数
- **AND** 按资源、域名、时间维度分析

#### Scenario: Performance metrics
- **WHEN** 管理员查看嵌入性能
- **THEN** 系统显示加载时间、错误率
- **AND** 支持按资源和时间段筛选
