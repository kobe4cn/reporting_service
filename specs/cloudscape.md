# Cloudscape Design System Skill

AWS Cloudscape Design System 生产级 React 组件开发完整指南。提供 97+ 组件的使用规范、设计令牌、间距系统、TypeScript 模式、组件组合最佳实践。

## Activation

当满足以下任一条件时激活此 skill：
- 项目 `package.json` 包含 `@cloudscape-design/components`
- 用户提及 "Cloudscape"、"AWS Design System" 或 "cloudscape.design"
- 用户请求构建 AWS 风格的管理控制台界面

**触发关键词**: Cloudscape, AWS UI, AWS Console, @cloudscape-design

---

# Part 1: Design Tokens & Visual Foundation

## 1.1 Spacing System (间距系统)

Cloudscape 使用 8px 基础网格系统，提供一致的间距体验。

### 基础间距值

| Token | 值 | 使用场景 |
|-------|-----|---------|
| `space-none` | 0px | 无间距 |
| `space-xxxs` | 2px | 极小间距（边框、分隔线） |
| `space-xxs` | 4px | 紧凑元素间距 |
| `space-xs` | 8px | 表单元素内部间距 |
| `space-s` | 12px | 相关元素间距 |
| `space-m` | 16px | 标准内容间距 |
| `space-l` | 20px | 容器内边距 |
| `space-xl` | 24px | 分组间距 |
| `space-xxl` | 32px | 大区块间距 |
| `space-xxxl` | 40px | 页面级间距 |

### 密度响应式间距

系统支持两种密度模式：**舒适模式 (Comfortable)** 和 **紧凑模式 (Compact)**

| Scaled Token | 舒适模式 | 紧凑模式 |
|--------------|---------|---------|
| `space-scaled-xs` | 8px | 4px |
| `space-scaled-s` | 12px | 8px |
| `space-scaled-m` | 16px | 12px |
| `space-scaled-l` | 20px | 16px |
| `space-scaled-xl` | 24px | 20px |
| `space-scaled-xxl` | 32px | 24px |

**关键规则**：
- **水平间距**：使用绝对值，保持内容宽度一致
- **垂直间距**：使用 scaled 值，根据密度模式自动调整

### SpaceBetween 组件间距

```typescript
import SpaceBetween from '@cloudscape-design/components/space-between';

// Size 选项映射
// 'xxxs' = 2px, 'xxs' = 4px, 'xs' = 8px, 's' = 12px
// 'm' = 16px, 'l' = 20px, 'xl' = 24px, 'xxl' = 32px

// 推荐用法
<SpaceBetween direction="vertical" size="l">  {/* 20px 间距 */}
  <Container>...</Container>
  <Container>...</Container>
</SpaceBetween>

<SpaceBetween direction="horizontal" size="xs">  {/* 8px 间距 */}
  <Button>Cancel</Button>
  <Button variant="primary">Submit</Button>
</SpaceBetween>
```

### Box 组件间距

```typescript
import Box from '@cloudscape-design/components/box';

// Padding/Margin 选项
// 'n' = 0px, 'xxxs' = 2px, 'xxs' = 4px, 'xs' = 8px
// 's' = 12px, 'm' = 16px, 'l' = 20px, 'xl' = 24px
// 'xxl' = 32px, 'xxxl' = 40px

// 统一间距
<Box padding="l" margin="m">内容</Box>

// 方向性间距
<Box padding={{ top: 'l', bottom: 's', horizontal: 'm' }}>
  内容
</Box>

// 单边间距
<Box margin={{ left: 'xl' }}>内容</Box>
```

### 容器间距规范

| 容器类型 | 水平内边距 | 顶部内边距 | 底部内边距 |
|---------|-----------|-----------|-----------|
| Container | 20px | 4px | 12px (scaled) |
| Header | 20px | 12px | 8px (scaled) |
| Footer | 20px | 12px (scaled) | 12px (scaled) |

---

## 1.2 Typography System (排版系统)

### 字体配置

```css
/* 基础字体 */
font-family: 'Open Sans', 'Helvetica Neue', Roboto, Arial, sans-serif;

/* 等宽字体 */
font-family-monospace: Monaco, Menlo, Consolas, 'Courier Prime', Courier, monospace;
```

### 字体大小和行高

| 类型 | 字体大小 | 行高 | 字重 | 字间距 |
|-----|---------|------|-----|-------|
| Display L | 42px | 48px | 700 | -0.03em |
| Heading XL | 24px | 30px | 700 | -0.02em |
| Heading L | 20px | 24px | 700 | -0.015em |
| Heading M | 18px | 22px | 700 | -0.01em |
| Heading S | 16px | 20px | 700 | -0.005em |
| Heading XS | 14px | 18px | 700 | 0 |
| Body M | 14px | 20px | 400 | 0 |
| Body S | 12px | 16px | 400 | 0.005em |

### Header 组件变体使用

```typescript
import Header from '@cloudscape-design/components/header';

// h1 - 页面主标题 (对应 Heading XL)
<Header variant="h1">Page Title</Header>

// h2 - 容器标题 (对应 Heading L)
<Header variant="h2">Container Title</Header>

// h3 - 分段标题 (对应 Heading M)
<Header variant="h3">Section Title</Header>

// awsui-h1-sticky - 粘性表格/卡片标题
<Header variant="awsui-h1-sticky">Sticky Table Title</Header>
```

---

## 1.3 Color System (颜色系统)

### 语义颜色

| 类型 | 用途 | 亮色模式 | 暗色模式 |
|-----|------|---------|---------|
| Primary | 主要交互 | 蓝色系 | 蓝色系 |
| Success | 成功状态 | 绿色 | 绿色 |
| Error | 错误状态 | 红色 | 红色 |
| Warning | 警告状态 | 橙色 | 橙色 |
| Info | 信息状态 | 蓝色 | 蓝色 |
| Neutral | 中性/禁用 | 灰色系 | 灰色系 |

### 背景色规范

| 用途 | 亮色模式 | 暗色模式 |
|-----|---------|---------|
| 页面背景 | #F2F3F3 | #0F1B2A |
| 容器背景 | #FFFFFF | #1A1F25 |
| 输入框背景 | #FFFFFF | #1A2029 |
| 悬停状态 | #F2F3F3 | #232F3E |
| 选中状态 | #E9EBED | #354150 |

### 边框颜色

| 用途 | 亮色模式 | 暗色模式 |
|-----|---------|---------|
| 默认分隔线 | #A5B1B8 | #505A64 |
| 次要分隔线 | #E9ECF0 | #3E4556 |
| 控件边框 | #6B7681 | #6B7681 |
| 焦点边框 | #0073BB | #539FE5 |

### StatusIndicator 颜色使用

```typescript
import StatusIndicator from '@cloudscape-design/components/status-indicator';

// 状态类型对应颜色
<StatusIndicator type="success">Completed</StatusIndicator>  // 绿色
<StatusIndicator type="error">Failed</StatusIndicator>       // 红色
<StatusIndicator type="warning">Warning</StatusIndicator>    // 橙色
<StatusIndicator type="info">Processing</StatusIndicator>    // 蓝色
<StatusIndicator type="stopped">Stopped</StatusIndicator>    // 灰色
<StatusIndicator type="pending">Pending</StatusIndicator>    // 灰色+动画
<StatusIndicator type="in-progress">In progress</StatusIndicator> // 蓝色+动画
<StatusIndicator type="loading">Loading</StatusIndicator>    // 动画
```

---

## 1.4 Border & Shadow (边框和阴影)

### 边框宽度

| 用途 | 宽度 |
|-----|-----|
| 分隔线 | 1px |
| 容器顶部边框 | 2px |
| 面板顶部边框 | 2px |
| 焦点边框 | 2px |

### 圆角规范

| 元素 | 圆角 |
|-----|-----|
| 按钮 | 20px (pill shape) |
| 容器 | 16px |
| 输入框 | 8px |
| 徽章 | 4px |
| 小元素 | 2px |

---

# Part 2: Component Architecture

## 2.1 TypeScript Patterns

### 组件导入模式

```typescript
// 推荐：单组件导入（tree-shaking 优化）
import Button from '@cloudscape-design/components/button';
import { ButtonProps } from '@cloudscape-design/components/button';

// 不推荐：全量导入
import { Button } from '@cloudscape-design/components';
```

### 事件处理模式

```typescript
// Cloudscape 使用 detail 对象包装事件数据
const handleChange: InputProps['onChange'] = ({ detail }) => {
  setValue(detail.value);
};

// 选择变更
const handleSelectionChange: TableProps<Item>['onSelectionChange'] = ({ detail }) => {
  setSelectedItems(detail.selectedItems);
};

// 内联写法
<Input
  value={value}
  onChange={({ detail }) => setValue(detail.value)}
/>
```

### 泛型组件使用

```typescript
// Table 泛型
interface Instance {
  id: string;
  name: string;
  state: string;
}

const columnDefinitions: TableProps.ColumnDefinition<Instance>[] = [
  { id: 'id', header: 'ID', cell: item => item.id },
  { id: 'name', header: 'Name', cell: item => item.name },
  { id: 'state', header: 'State', cell: item => <StatusIndicator>{item.state}</StatusIndicator> },
];

<Table<Instance>
  items={instances}
  columnDefinitions={columnDefinitions}
/>
```

### 受控组件模式

```typescript
// 完整的受控组件示例
const [inputValue, setInputValue] = useState<string>('');
const [selectValue, setSelectValue] = useState<SelectProps.Option | null>(null);
const [checked, setChecked] = useState<boolean>(false);

<Input
  value={inputValue}
  onChange={({ detail }) => setInputValue(detail.value)}
/>

<Select
  selectedOption={selectValue}
  onChange={({ detail }) => setSelectValue(detail.selectedOption)}
  options={options}
/>

<Checkbox
  checked={checked}
  onChange={({ detail }) => setChecked(detail.checked)}
>
  Label
</Checkbox>
```

---

## 2.2 Component Slot System

Cloudscape 组件采用 **Slot 模式** 进行内容组合。

### Header Slots

```typescript
<Header
  variant="h1"

  // 操作按钮 - 右对齐
  actions={
    <SpaceBetween direction="horizontal" size="xs">
      <Button>Secondary</Button>
      <Button variant="primary">Primary</Button>
    </SpaceBetween>
  }

  // 信息链接 - 标题右侧
  info={<Link variant="info">Info</Link>}

  // 描述文本 - 标题下方
  description="Page description text"

  // 计数器 - 标题右侧
  counter="(10)"
>
  Page Title
</Header>
```

### Container Slots

```typescript
<Container
  // 头部 - 支持 Header 组件或字符串
  header={
    <Header
      variant="h2"
      description="Container description"
      actions={<Button>Action</Button>}
    >
      Container Title
    </Header>
  }

  // 底部 - 操作区域或附加信息
  footer={
    <SpaceBetween direction="horizontal" size="xs">
      <Button variant="link">Cancel</Button>
      <Button variant="primary">Save</Button>
    </SpaceBetween>
  }

  // 媒体内容 - 图片/视频
  media={{
    content: <img src="/image.jpg" alt="Description" />,
    position: 'top',  // 'top' | 'side'
    height: '200px',  // position='top' 时有效
  }}

  // 间距控制
  disableHeaderPaddings={false}
  disableContentPaddings={false}
>
  Main content here
</Container>
```

### Table Slots

```typescript
<Table<Item>
  items={items}
  columnDefinitions={columns}

  // 表头
  header={
    <Header
      variant="awsui-h1-sticky"
      counter={`(${items.length})`}
      actions={
        <SpaceBetween direction="horizontal" size="xs">
          <Button>Edit</Button>
          <Button variant="primary">Create</Button>
        </SpaceBetween>
      }
    >
      Resources
    </Header>
  }

  // 过滤器
  filter={
    <TextFilter
      filteringText={filterText}
      onChange={({ detail }) => setFilterText(detail.filteringText)}
      filteringPlaceholder="Find resources"
    />
  }

  // 分页
  pagination={
    <Pagination
      currentPageIndex={currentPage}
      pagesCount={totalPages}
      onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
    />
  }

  // 首选项
  preferences={
    <CollectionPreferences
      title="Preferences"
      confirmLabel="Confirm"
      cancelLabel="Cancel"
      preferences={preferences}
      onConfirm={({ detail }) => setPreferences(detail)}
    />
  }

  // 空状态
  empty={
    <Box textAlign="center" color="inherit">
      <b>No resources</b>
      <Box variant="p" color="inherit">
        No resources to display.
      </Box>
      <Button>Create resource</Button>
    </Box>
  }
/>
```

---

# Part 3: Layout Patterns

## 3.1 Page Layout Structure

### AppLayout - 完整应用布局

```typescript
import AppLayout from '@cloudscape-design/components/app-layout';
import BreadcrumbGroup from '@cloudscape-design/components/breadcrumb-group';
import SideNavigation from '@cloudscape-design/components/side-navigation';
import Flashbar from '@cloudscape-design/components/flashbar';

const App: React.FC = () => {
  const [navigationOpen, setNavigationOpen] = useState<boolean>(true);
  const [toolsOpen, setToolsOpen] = useState<boolean>(false);

  return (
    <AppLayout
      // 内容类型 - 影响默认样式
      contentType="table"  // 'default' | 'table' | 'cards' | 'wizard' | 'dashboard'

      // 面包屑导航
      breadcrumbs={
        <BreadcrumbGroup
          items={[
            { text: 'Home', href: '/' },
            { text: 'Resources', href: '/resources' },
          ]}
        />
      }

      // 侧边导航
      navigation={
        <SideNavigation
          header={{ text: 'Service', href: '/' }}
          items={[
            { type: 'link', text: 'Dashboard', href: '/dashboard' },
            { type: 'link', text: 'Resources', href: '/resources' },
            { type: 'divider' },
            { type: 'link', text: 'Settings', href: '/settings' },
          ]}
        />
      }
      navigationOpen={navigationOpen}
      onNavigationChange={({ detail }) => setNavigationOpen(detail.open)}
      navigationWidth={280}

      // 工具面板（帮助面板）
      tools={<HelpPanel />}
      toolsOpen={toolsOpen}
      onToolsChange={({ detail }) => setToolsOpen(detail.open)}
      toolsWidth={280}

      // 通知
      notifications={
        <Flashbar items={notifications} />
      }
      stickyNotifications={true}

      // 分割面板
      splitPanel={
        <SplitPanel header="Details">
          Selected item details
        </SplitPanel>
      }
      splitPanelPreferences={{ position: 'side' }}

      // 主内容
      content={<MainContent />}

      // 尺寸控制
      maxContentWidth={1280}

      // 可访问性
      ariaLabels={{
        navigation: 'Navigation drawer',
        navigationClose: 'Close navigation',
        navigationToggle: 'Toggle navigation',
        tools: 'Help panel',
        toolsClose: 'Close help panel',
        toolsToggle: 'Toggle help panel',
      }}
    />
  );
};
```

### ContentLayout - 内容区域布局

```typescript
import ContentLayout from '@cloudscape-design/components/content-layout';

<ContentLayout
  // 头部区域
  header={
    <Header
      variant="h1"
      description="Create and configure a new distribution"
      actions={<Button variant="primary">Create</Button>}
    >
      Create Distribution
    </Header>
  }

  // 头部变体
  headerVariant="default"  // 'default' | 'high-contrast' | 'divider'

  // 最大宽度
  maxContentWidth={800}

  // 禁用头部与内容重叠效果
  disableOverlap={false}
>
  <SpaceBetween size="l">
    <Container header={<Header variant="h2">Step 1</Header>}>
      Content
    </Container>
    <Container header={<Header variant="h2">Step 2</Header>}>
      Content
    </Container>
  </SpaceBetween>
</ContentLayout>
```

## 3.2 Grid Layout

### ColumnLayout - 响应式列布局

```typescript
import ColumnLayout from '@cloudscape-design/components/column-layout';

// 基础用法
<ColumnLayout columns={2}>
  <Container>Column 1</Container>
  <Container>Column 2</Container>
</ColumnLayout>

// 带边框的文本网格
<ColumnLayout columns={4} variant="text-grid" borders="vertical">
  <div>
    <Box variant="awsui-key-label">Status</Box>
    <StatusIndicator type="success">Active</StatusIndicator>
  </div>
  <div>
    <Box variant="awsui-key-label">Type</Box>
    <div>t2.micro</div>
  </div>
  <div>
    <Box variant="awsui-key-label">Region</Box>
    <div>us-east-1</div>
  </div>
  <div>
    <Box variant="awsui-key-label">Created</Box>
    <div>2024-01-01</div>
  </div>
</ColumnLayout>

// 自定义最小列宽
<ColumnLayout columns={3} minColumnWidth={200}>
  {items.map(item => <Card key={item.id}>{item.name}</Card>)}
</ColumnLayout>
```

### Grid - 高级网格布局

```typescript
import Grid from '@cloudscape-design/components/grid';

// 12 列网格系统
<Grid
  gridDefinition={[
    { colspan: 8 },  // 主内容区域
    { colspan: 4 },  // 侧边栏
  ]}
>
  <Container>Main Content (8/12)</Container>
  <Container>Sidebar (4/12)</Container>
</Grid>

// 响应式网格
<Grid
  gridDefinition={[
    { colspan: { default: 12, s: 6, m: 4 } },
    { colspan: { default: 12, s: 6, m: 4 } },
    { colspan: { default: 12, s: 12, m: 4 } },
  ]}
>
  <Container>Item 1</Container>
  <Container>Item 2</Container>
  <Container>Item 3</Container>
</Grid>
```

---

## 3.3 Cards Layout

### Cards - 卡片网格视图

```typescript
import Cards from '@cloudscape-design/components/cards';

interface Resource {
  id: string;
  name: string;
  description: string;
  status: string;
  type: string;
}

const cardDefinition: CardsProps.CardDefinition<Resource> = {
  header: item => (
    <Link href={`/resources/${item.id}`} fontSize="heading-m">
      {item.name}
    </Link>
  ),
  sections: [
    {
      id: 'description',
      header: 'Description',
      content: item => item.description,
    },
    {
      id: 'status',
      header: 'Status',
      content: item => <StatusIndicator>{item.status}</StatusIndicator>,
      width: 50,  // 百分比宽度，可并排显示
    },
    {
      id: 'type',
      header: 'Type',
      content: item => item.type,
      width: 50,
    },
  ],
};

<Cards<Resource>
  items={resources}
  cardDefinition={cardDefinition}

  // 响应式列数
  cardsPerRow={[
    { cards: 1 },                    // 默认 1 列
    { minWidth: 500, cards: 2 },     // ≥500px 2 列
    { minWidth: 800, cards: 3 },     // ≥800px 3 列
    { minWidth: 1100, cards: 4 },    // ≥1100px 4 列
  ]}

  // 与 Table 类似的 slots
  header={<Header>Resources</Header>}
  filter={<TextFilter {...filterProps} />}
  pagination={<Pagination {...paginationProps} />}
  preferences={<CollectionPreferences {...prefsProps} />}

  // 选择
  selectionType="multi"
  selectedItems={selectedItems}
  onSelectionChange={({ detail }) => setSelectedItems(detail.selectedItems)}

  // 变体
  variant="full-page"  // 'container' | 'full-page'
  stickyHeader={true}

  // 空状态
  empty={<EmptyState />}
  loading={isLoading}
  loadingText="Loading resources"
/>
```

---

# Part 4: Form Patterns

## 4.1 Form Structure

### 标准表单布局

```typescript
import Form from '@cloudscape-design/components/form';
import FormField from '@cloudscape-design/components/form-field';
import Input from '@cloudscape-design/components/input';
import Select from '@cloudscape-design/components/select';
import Textarea from '@cloudscape-design/components/textarea';

interface FormData {
  name: string;
  type: SelectProps.Option | null;
  description: string;
}

const ResourceForm: React.FC = () => {
  const [formData, setFormData] = useState<FormData>({
    name: '',
    type: null,
    description: '',
  });
  const [errors, setErrors] = useState<Partial<Record<keyof FormData, string>>>({});
  const [isSubmitting, setIsSubmitting] = useState<boolean>(false);

  const validate = (): boolean => {
    const newErrors: typeof errors = {};
    if (!formData.name.trim()) {
      newErrors.name = 'Name is required';
    }
    if (!formData.type) {
      newErrors.type = 'Type is required';
    }
    setErrors(newErrors);
    return Object.keys(newErrors).length === 0;
  };

  const handleSubmit = async () => {
    if (!validate()) return;
    setIsSubmitting(true);
    try {
      await createResource(formData);
    } finally {
      setIsSubmitting(false);
    }
  };

  return (
    <Form
      // 操作按钮
      actions={
        <SpaceBetween direction="horizontal" size="xs">
          <Button variant="link" href="/resources">Cancel</Button>
          <Button
            variant="primary"
            loading={isSubmitting}
            onClick={handleSubmit}
          >
            Create
          </Button>
        </SpaceBetween>
      }

      // 次要操作
      secondaryActions={
        <Button>Save as draft</Button>
      }

      // 表单级错误
      errorText={errors.form}
      errorIconAriaLabel="Error"
    >
      <SpaceBetween direction="vertical" size="l">
        {/* 必填字段 */}
        <FormField
          label="Name"
          description="Enter a unique name for this resource"
          constraintText="Maximum 256 characters"
          errorText={errors.name}
        >
          <Input
            value={formData.name}
            onChange={({ detail }) =>
              setFormData(prev => ({ ...prev, name: detail.value }))
            }
            placeholder="my-resource"
          />
        </FormField>

        {/* 下拉选择 */}
        <FormField
          label="Type"
          errorText={errors.type}
        >
          <Select
            selectedOption={formData.type}
            onChange={({ detail }) =>
              setFormData(prev => ({ ...prev, type: detail.selectedOption }))
            }
            options={[
              { label: 'Standard', value: 'standard' },
              { label: 'Premium', value: 'premium' },
            ]}
            placeholder="Select a type"
          />
        </FormField>

        {/* 可选字段 */}
        <FormField
          label={
            <span>
              Description <i>- optional</i>
            </span>
          }
        >
          <Textarea
            value={formData.description}
            onChange={({ detail }) =>
              setFormData(prev => ({ ...prev, description: detail.value }))
            }
            rows={4}
          />
        </FormField>
      </SpaceBetween>
    </Form>
  );
};
```

## 4.2 Form Field Spacing Rules

| 场景 | 推荐间距 |
|-----|---------|
| 表单字段之间 | `size="l"` (20px) |
| 分组内字段 | `size="m"` (16px) |
| 相关联的字段 | `size="s"` (12px) |
| 操作按钮之间 | `size="xs"` (8px) |

---

# Part 5: Data Display Patterns

## 5.1 Table Component

### 完整表格配置

```typescript
import Table, { TableProps } from '@cloudscape-design/components/table';
import { useCollection } from '@cloudscape-design/collection-hooks';

interface Instance {
  id: string;
  name: string;
  state: 'running' | 'stopped' | 'pending';
  type: string;
  launchTime: Date;
}

const InstanceTable: React.FC<{ instances: Instance[] }> = ({ instances }) => {
  // 使用 Collection Hooks 管理排序、筛选、分页
  const {
    items,
    filterProps,
    paginationProps,
    collectionProps,
  } = useCollection(instances, {
    filtering: {
      empty: <EmptyState title="No instances" />,
      noMatch: <NoMatchState />,
    },
    pagination: { pageSize: 20 },
    sorting: { defaultState: { sortingColumn: { sortingField: 'name' } } },
    selection: {},
  });

  const columnDefinitions: TableProps.ColumnDefinition<Instance>[] = [
    {
      id: 'name',
      header: 'Name',
      cell: item => <Link href={`/instances/${item.id}`}>{item.name}</Link>,
      sortingField: 'name',
      isRowHeader: true,
      width: 200,
      minWidth: 150,
    },
    {
      id: 'state',
      header: 'State',
      cell: item => (
        <StatusIndicator
          type={item.state === 'running' ? 'success' : item.state === 'stopped' ? 'stopped' : 'pending'}
        >
          {item.state}
        </StatusIndicator>
      ),
      sortingField: 'state',
      width: 120,
    },
    {
      id: 'type',
      header: 'Type',
      cell: item => item.type,
      sortingField: 'type',
    },
    {
      id: 'launchTime',
      header: 'Launch time',
      cell: item => item.launchTime.toLocaleDateString(),
      sortingComparator: (a, b) => a.launchTime.getTime() - b.launchTime.getTime(),
    },
  ];

  return (
    <Table<Instance>
      {...collectionProps}
      items={items}
      columnDefinitions={columnDefinitions}

      // 变体
      variant="full-page"  // 'container' | 'embedded' | 'borderless' | 'stacked' | 'full-page'

      // 粘性配置
      stickyHeader={true}
      stickyColumns={{ first: 1, last: 0 }}

      // 选择
      selectionType="multi"
      trackBy="id"

      // 内容密度
      contentDensity="comfortable"  // 'comfortable' | 'compact'

      // 行样式
      wrapLines={false}
      stripedRows={true}

      // 列调整
      resizableColumns={true}
      onColumnWidthsChange={({ detail }) => saveColumnWidths(detail.widths)}

      // 可访问性
      ariaLabels={{
        tableLabel: 'Instances',
        selectionGroupLabel: 'Instance selection',
        allItemsSelectionLabel: ({ selectedItems }) =>
          `${selectedItems.length} instance${selectedItems.length > 1 ? 's' : ''} selected`,
        itemSelectionLabel: (data, item) => `Select ${item.name}`,
      }}

      // Slots
      header={
        <Header
          variant="awsui-h1-sticky"
          counter={`(${instances.length})`}
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              <Button disabled={collectionProps.selectedItems?.length !== 1}>
                View details
              </Button>
              <Button variant="primary">Launch instance</Button>
            </SpaceBetween>
          }
        >
          Instances
        </Header>
      }
      filter={<TextFilter {...filterProps} filteringPlaceholder="Find instances" />}
      pagination={<Pagination {...paginationProps} />}
    />
  );
};
```

## 5.2 KeyValuePairs - 属性详情

```typescript
import KeyValuePairs from '@cloudscape-design/components/key-value-pairs';

<KeyValuePairs
  columns={4}  // 1-4 列
  items={[
    {
      label: 'Instance ID',
      value: 'i-1234567890abcdef0',
    },
    {
      label: 'Instance state',
      value: <StatusIndicator type="success">Running</StatusIndicator>,
    },
    {
      label: 'Instance type',
      value: 't2.micro',
      info: <Link variant="info">Info</Link>,  // 可选信息链接
    },
    {
      label: 'Public IPv4',
      value: '54.123.45.67',
    },
    {
      label: 'Availability zone',
      value: 'us-east-1a',
    },
    {
      label: 'Launch time',
      value: '2024-01-15 10:30:00 UTC',
    },
  ]}
/>
```

---

# Part 6: Chart Components (图表组件)

## 6.1 Chart Data Types

```typescript
// 所有直角坐标系图表支持的 X 轴类型
type ChartDataTypes = number | string | Date;

// 数据点结构
interface Datum<T> {
  x: T;       // X 轴值
  y: number;  // Y 轴值（必须是数值）
}

// 坐标轴类型
type XScaleType = 'linear' | 'log' | 'time' | 'categorical';
type YScaleType = 'linear' | 'log';
```

## 6.2 BarChart - 柱状图

```typescript
import BarChart, { BarChartProps } from '@cloudscape-design/components/bar-chart';

// 数据系列类型
type BarSeries<T> = {
  type: 'bar';
  title: string;
  data: Array<{ x: T; y: number }>;
  color?: string;
  valueFormatter?: (y: number, x: T) => string;
} | {
  type: 'threshold';
  title: string;
  y: number;
};

// 基础用法
<BarChart<string>
  series={[
    {
      type: 'bar',
      title: 'Revenue',
      data: [
        { x: 'Q1', y: 150000 },
        { x: 'Q2', y: 180000 },
        { x: 'Q3', y: 220000 },
        { x: 'Q4', y: 195000 },
      ],
      valueFormatter: (y) => `$${(y / 1000).toFixed(0)}K`,
    },
    {
      type: 'threshold',
      title: 'Target',
      y: 200000,
    },
  ]}
  xScaleType="categorical"
  xTitle="Quarter"
  yTitle="Revenue (USD)"
  height={300}

  // 图例和过滤
  hideLegend={false}
  hideFilter={false}
  legendTitle="Metrics"

  // 状态
  statusType="finished"
  loadingText="Loading chart data"
  errorText="Error loading data"
  recoveryText="Retry"

  // 可访问性
  ariaLabel="Quarterly revenue bar chart"
  ariaDescription="Shows revenue performance across four quarters"
/>

// 堆叠柱状图
<BarChart<string>
  series={[
    { type: 'bar', title: 'Product A', data: [...] },
    { type: 'bar', title: 'Product B', data: [...] },
    { type: 'bar', title: 'Product C', data: [...] },
  ]}
  stackedBars={true}
  xScaleType="categorical"
/>

// 水平柱状图
<BarChart<string>
  series={[...]}
  horizontalBars={true}
  xScaleType="categorical"
/>
```

## 6.3 LineChart - 折线图

```typescript
import LineChart from '@cloudscape-design/components/line-chart';

// 时间序列数据
<LineChart<Date>
  series={[
    {
      type: 'line',
      title: 'Requests',
      data: [
        { x: new Date('2024-01-01'), y: 1200 },
        { x: new Date('2024-01-02'), y: 1350 },
        { x: new Date('2024-01-03'), y: 1100 },
        { x: new Date('2024-01-04'), y: 1500 },
      ],
    },
    {
      type: 'line',
      title: 'Errors',
      data: [...],
      color: '#ff0000',
    },
    {
      type: 'threshold',
      title: 'SLA Limit',
      y: 100,
    },
  ]}
  xScaleType="time"
  xTitle="Date"
  yTitle="Count"
  height={300}

  // 详情弹窗配置
  detailPopoverSize="medium"
  detailPopoverFooter={xValue => (
    <Link href={`/metrics?date=${xValue.toISOString()}`}>View details</Link>
  )}

  i18nStrings={{
    xTickFormatter: (date) => date.toLocaleDateString(),
    yTickFormatter: (value) => value.toLocaleString(),
  }}
/>
```

## 6.4 AreaChart - 区域图

```typescript
import AreaChart from '@cloudscape-design/components/area-chart';

// 区域图（所有 area 系列必须有相同的 X 值）
<AreaChart<number>
  series={[
    {
      type: 'area',
      title: 'P50 Latency',
      data: [
        { x: 0, y: 28 },
        { x: 1, y: 32 },
        { x: 2, y: 25 },
      ],
    },
    {
      type: 'area',
      title: 'P90 Latency',
      data: [
        { x: 0, y: 120 },
        { x: 1, y: 150 },
        { x: 2, y: 95 },
      ],
    },
    {
      type: 'threshold',
      title: 'Limit',
      y: 200,
    },
  ]}
  xScaleType="linear"
  yDomain={[0, 250]}
  xTitle="Time (minutes)"
  yTitle="Latency (ms)"
/>
```

## 6.5 PieChart - 饼图/圆环图

```typescript
import PieChart, { PieChartProps } from '@cloudscape-design/components/pie-chart';

interface SegmentData {
  title: string;
  value: number;
  description?: string;
}

// 基础饼图
<PieChart<SegmentData>
  data={[
    { title: 'Running', value: 60 },
    { title: 'Stopped', value: 25 },
    { title: 'Pending', value: 15 },
  ]}
  size="medium"  // 'small' | 'medium' | 'large'
  variant="pie"

  // 详情配置
  detailPopoverContent={(segment, total) => [
    { key: 'Count', value: segment.value },
    { key: 'Percentage', value: `${((segment.value / total) * 100).toFixed(1)}%` },
  ]}

  ariaLabel="Instance state distribution"
/>

// 圆环图（带中心指标）
<PieChart<SegmentData>
  data={[
    { title: 'Completed', value: 85 },
    { title: 'In Progress', value: 10 },
    { title: 'Failed', value: 5 },
  ]}
  variant="donut"
  size="large"

  // 中心显示
  innerMetricValue="85%"
  innerMetricDescription="Success rate"

  // 隐藏分段标签（仅显示图例）
  hideTitles={true}
/>
```

## 6.6 MixedLineBarChart - 混合图表

```typescript
import MixedLineBarChart from '@cloudscape-design/components/mixed-line-bar-chart';

// 柱状图 + 折线图组合
<MixedLineBarChart<string>
  series={[
    {
      type: 'bar',
      title: 'Revenue',
      data: [
        { x: 'Jan', y: 100000 },
        { x: 'Feb', y: 120000 },
        { x: 'Mar', y: 150000 },
      ],
    },
    {
      type: 'line',
      title: 'Growth Rate',
      data: [
        { x: 'Jan', y: 5 },
        { x: 'Feb', y: 8 },
        { x: 'Mar', y: 12 },
      ],
    },
    {
      type: 'threshold',
      title: 'Target',
      y: 130000,
    },
  ]}
  xScaleType="categorical"
  xTitle="Month"
  yTitle="Revenue (USD)"
/>
```

## 6.7 Chart Best Practices

### 数据格式化

```typescript
// 货币格式化
const currencyFormatter = (value: number) =>
  new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' }).format(value);

// 百分比格式化
const percentFormatter = (value: number) => `${value.toFixed(1)}%`;

// 大数值格式化
const compactFormatter = (value: number) => {
  if (value >= 1000000) return `${(value / 1000000).toFixed(1)}M`;
  if (value >= 1000) return `${(value / 1000).toFixed(1)}K`;
  return value.toString();
};

// 使用
<BarChart
  series={[{
    type: 'bar',
    title: 'Revenue',
    data: data,
    valueFormatter: currencyFormatter,
  }]}
  yTickFormatter={compactFormatter}
/>
```

### 响应式高度

```typescript
// 固定高度
<BarChart height={400} ... />

// 自适应父容器高度
<div style={{ height: '50vh' }}>
  <BarChart fitHeight={true} ... />
</div>
```

### 状态处理

```typescript
<BarChart
  series={series}
  statusType={isLoading ? 'loading' : hasError ? 'error' : 'finished'}
  loadingText="Loading chart data..."
  errorText="Failed to load data"
  recoveryText="Try again"
  onRecoveryClick={() => refetch()}
  empty={
    <Box textAlign="center">
      <b>No data available</b>
      <Box variant="p">There is no data to display.</Box>
    </Box>
  }
/>
```

---

# Part 7: Feedback Components

## 7.1 Flashbar - 页面级通知

```typescript
import Flashbar, { FlashbarProps } from '@cloudscape-design/components/flashbar';

const [notifications, setNotifications] = useState<FlashbarProps.MessageDefinition[]>([]);

const addNotification = (type: FlashbarProps.Type, content: string) => {
  const id = `notification-${Date.now()}`;
  setNotifications(prev => [
    ...prev,
    {
      id,
      type,  // 'success' | 'error' | 'warning' | 'info' | 'in-progress'
      content,
      dismissible: true,
      dismissLabel: 'Dismiss',
      onDismiss: () => setNotifications(prev => prev.filter(n => n.id !== id)),

      // 可选：操作按钮
      action: type === 'error' ? (
        <Button onClick={() => retry()}>Retry</Button>
      ) : undefined,

      // 可选：加载状态
      loading: type === 'in-progress',
    },
  ]);
};

// 使用
<Flashbar
  items={notifications}
  stackItems={true}  // 堆叠多条通知
/>
```

## 7.2 Alert - 上下文内警告

```typescript
import Alert from '@cloudscape-design/components/alert';

// 信息提示
<Alert
  type="info"
  header="Information"
>
  This is an informational message.
</Alert>

// 可关闭的警告
<Alert
  type="warning"
  dismissible={true}
  onDismiss={() => setVisible(false)}
  visible={visible}
>
  Please review your settings before proceeding.
</Alert>

// 带操作按钮的错误
<Alert
  type="error"
  header="Error"
  action={<Button>View logs</Button>}
>
  The operation failed. Please try again.
</Alert>
```

## 7.3 Modal - 模态对话框

```typescript
import Modal from '@cloudscape-design/components/modal';

const [visible, setVisible] = useState<boolean>(false);

<Modal
  visible={visible}
  onDismiss={() => setVisible(false)}

  // 大小
  size="medium"  // 'small' | 'medium' | 'large' | 'max'

  // 头部
  header="Confirm deletion"

  // 底部操作
  footer={
    <Box float="right">
      <SpaceBetween direction="horizontal" size="xs">
        <Button variant="link" onClick={() => setVisible(false)}>
          Cancel
        </Button>
        <Button variant="primary" onClick={handleDelete}>
          Delete
        </Button>
      </SpaceBetween>
    </Box>
  }

  // 关闭按钮标签
  closeAriaLabel="Close dialog"
>
  <SpaceBetween size="m">
    <Box variant="span">
      Are you sure you want to delete <b>{resourceName}</b>?
    </Box>
    <Alert type="warning">
      This action cannot be undone.
    </Alert>
  </SpaceBetween>
</Modal>
```

---

# Part 8: Navigation Components

## 8.1 SideNavigation

```typescript
import SideNavigation, { SideNavigationProps } from '@cloudscape-design/components/side-navigation';

const navItems: SideNavigationProps.Item[] = [
  { type: 'link', text: 'Dashboard', href: '/dashboard' },
  { type: 'link', text: 'Instances', href: '/instances' },
  { type: 'divider' },
  {
    type: 'section',
    text: 'Resources',
    items: [
      { type: 'link', text: 'Volumes', href: '/volumes' },
      { type: 'link', text: 'Snapshots', href: '/snapshots' },
    ],
  },
  {
    type: 'expandable-link-group',
    text: 'Settings',
    href: '/settings',
    items: [
      { type: 'link', text: 'General', href: '/settings/general' },
      { type: 'link', text: 'Security', href: '/settings/security' },
    ],
  },
  { type: 'divider' },
  {
    type: 'link',
    text: 'Documentation',
    href: 'https://docs.example.com',
    external: true,
  },
];

<SideNavigation
  header={{
    text: 'Service Name',
    href: '/',
  }}
  items={navItems}
  activeHref={currentPath}
/>
```

## 8.2 BreadcrumbGroup

```typescript
import BreadcrumbGroup from '@cloudscape-design/components/breadcrumb-group';

<BreadcrumbGroup
  items={[
    { text: 'Home', href: '/' },
    { text: 'Instances', href: '/instances' },
    { text: 'i-1234567890', href: '/instances/i-1234567890' },
  ]}
  ariaLabel="Breadcrumbs"
  onFollow={event => {
    event.preventDefault();
    navigate(event.detail.href);
  }}
/>
```

## 8.3 Tabs

```typescript
import Tabs, { TabsProps } from '@cloudscape-design/components/tabs';

const [activeTabId, setActiveTabId] = useState<string>('details');

const tabs: TabsProps.Tab[] = [
  {
    id: 'details',
    label: 'Details',
    content: <DetailsPanel />,
  },
  {
    id: 'monitoring',
    label: 'Monitoring',
    content: <MonitoringPanel />,
  },
  {
    id: 'tags',
    label: 'Tags',
    content: <TagsPanel />,
    disabled: !hasPermission,
  },
];

<Tabs
  tabs={tabs}
  activeTabId={activeTabId}
  onChange={({ detail }) => setActiveTabId(detail.activeTabId)}

  // 变体
  variant="default"  // 'default' | 'container' | 'stacked'

  // 适应容器高度
  fitHeight={false}
/>
```

---

# Part 9: Wizard Component

```typescript
import Wizard, { WizardProps } from '@cloudscape-design/components/wizard';

const [activeStepIndex, setActiveStepIndex] = useState<number>(0);
const [isLoading, setIsLoading] = useState<boolean>(false);

const steps: WizardProps.Step[] = [
  {
    title: 'Choose instance type',
    description: 'Select the appropriate instance type for your workload',
    content: <Step1Content />,
    isOptional: false,
  },
  {
    title: 'Configure storage',
    info: <Link variant="info">Learn more</Link>,
    content: <Step2Content />,
  },
  {
    title: 'Review and create',
    content: <ReviewContent />,
    errorText: validationError,
  },
];

<Wizard
  steps={steps}
  activeStepIndex={activeStepIndex}

  // 导航
  onNavigate={({ detail }) => {
    if (validateCurrentStep()) {
      setActiveStepIndex(detail.requestedStepIndex);
    }
  }}

  // 提交
  onSubmit={handleCreate}

  // 取消
  onCancel={() => navigate('/instances')}

  // 加载状态
  isLoadingNextStep={isLoading}

  // 允许跳过步骤
  allowSkipTo={true}

  // 国际化
  i18nStrings={{
    stepNumberLabel: (step) => `Step ${step}`,
    collapsedStepsLabel: (step, total) => `Step ${step} of ${total}`,
    navigationAriaLabel: 'Steps',
    cancelButton: 'Cancel',
    previousButton: 'Previous',
    nextButton: 'Next',
    submitButton: 'Create instance',
    optional: '- optional',
  }}
/>
```

---

# Part 10: Best Practices

## 10.1 Accessibility

### ARIA Labels 规范

```typescript
// Table
<Table
  ariaLabels={{
    tableLabel: 'Resources',
    selectionGroupLabel: 'Resource selection',
    allItemsSelectionLabel: ({ selectedItems }) =>
      `${selectedItems.length} item${selectedItems.length > 1 ? 's' : ''} selected`,
    itemSelectionLabel: (data, item) => `Select ${item.name}`,
  }}
/>

// Icon-only Button
<Button
  variant="icon"
  iconName="refresh"
  ariaLabel="Refresh data"
/>

// Chart
<BarChart
  ariaLabel="Monthly revenue chart"
  ariaDescription="Shows revenue trends over the past 12 months"
/>
```

### 键盘导航

- 所有交互元素可通过 Tab 键访问
- Modal 自动实现焦点陷阱
- Table 支持 `enableKeyboardNavigation` 增强导航

## 10.2 Internationalization

```typescript
// 组件级 i18n
<Pagination
  i18nStrings={{
    nextPageLabel: '下一页',
    previousPageLabel: '上一页',
    pageLabel: (pageNumber) => `第 ${pageNumber} 页`,
  }}
/>

// 外部链接
<Button
  external
  href="https://docs.example.com"
  i18nStrings={{
    externalIconAriaLabel: '在新标签页中打开',
  }}
>
  Documentation
</Button>
```

## 10.3 Performance

### Memoization

```typescript
// 缓存列定义
const columnDefinitions = useMemo<TableProps.ColumnDefinition<Item>[]>(() => [
  { id: 'name', header: 'Name', cell: item => item.name },
  { id: 'status', header: 'Status', cell: item => <StatusIndicator>{item.status}</StatusIndicator> },
], []);

// 缓存事件处理器
const handleSelectionChange = useCallback<
  NonCancelableEventHandler<TableProps.SelectionChangeDetail<Item>>
>(({ detail }) => {
  setSelectedItems(detail.selectedItems);
}, []);
```

### 大数据处理

```typescript
// 使用分页
<Table
  items={currentPageItems}
  pagination={<Pagination {...paginationProps} />}
/>

// 使用 Collection Hooks
const { items, paginationProps } = useCollection(allItems, {
  pagination: { pageSize: 50 },
});
```

## 10.4 Testing

```typescript
import { render } from '@testing-library/react';
import createWrapper from '@cloudscape-design/components/test-utils/dom';

test('table renders items correctly', () => {
  const { container } = render(<MyTable items={mockItems} />);
  const wrapper = createWrapper(container);
  const table = wrapper.findTable();

  expect(table?.findRows()).toHaveLength(mockItems.length);
  expect(table?.findColumnHeaders()).toHaveLength(4);
});

test('button triggers action', async () => {
  const onClickMock = jest.fn();
  const { container } = render(<Button onClick={onClickMock}>Click me</Button>);
  const wrapper = createWrapper(container);

  wrapper.findButton()?.click();
  expect(onClickMock).toHaveBeenCalled();
});
```

---

# Part 11: Real-time Documentation Query

当需要查询最新的 Cloudscape 文档时，使用 Context7 MCP 服务：

**查询流程**：
1. 解析库 ID：`mcp__context7__resolve-library-id`
2. 查询文档：`mcp__context7__query-docs`

**查询触发条件**：
- 用户询问特定组件的 API 或属性
- 需要确认组件最新用法
- 遇到不熟悉的组件配置
- 需要查看官方示例代码

**示例查询**：
```
libraryId: "/cloudscape-design/components"
query: "Table inline editing configuration"
```

---

# Part 12: UI/UX Page Templates

## 12.1 列表页模板 (List Page)

完整的列表页面结构，包含筛选、排序、分页和批量操作：

```typescript
import React, { useState } from 'react';
import AppLayout from '@cloudscape-design/components/app-layout';
import Table, { TableProps } from '@cloudscape-design/components/table';
import Header from '@cloudscape-design/components/header';
import Button from '@cloudscape-design/components/button';
import SpaceBetween from '@cloudscape-design/components/space-between';
import Pagination from '@cloudscape-design/components/pagination';
import TextFilter from '@cloudscape-design/components/text-filter';
import CollectionPreferences from '@cloudscape-design/components/collection-preferences';
import BreadcrumbGroup from '@cloudscape-design/components/breadcrumb-group';
import { useCollection } from '@cloudscape-design/collection-hooks';

interface Instance {
  id: string;
  name: string;
  state: 'running' | 'stopped' | 'pending';
  type: string;
}

const ListPage: React.FC = () => {
  const [selectedItems, setSelectedItems] = useState<Instance[]>([]);

  const { items, filterProps, paginationProps, collectionProps } = useCollection(
    allInstances,
    {
      filtering: {
        empty: <EmptyState title="No instances" subtitle="No instances to display" />,
        noMatch: <NoMatchState onClearFilter={() => filterProps.onChange({ filteringText: '' })} />,
      },
      pagination: { pageSize: 20 },
      sorting: { defaultState: { sortingColumn: columnDefinitions[0] } },
      selection: {},
    }
  );

  return (
    <AppLayout
      contentType="table"
      breadcrumbs={
        <BreadcrumbGroup items={[
          { text: 'Home', href: '/' },
          { text: 'Instances', href: '/instances' },
        ]} />
      }
      content={
        <Table<Instance>
          {...collectionProps}
          variant="full-page"
          stickyHeader={true}
          selectionType="multi"
          selectedItems={selectedItems}
          onSelectionChange={({ detail }) => setSelectedItems(detail.selectedItems)}
          columnDefinitions={columnDefinitions}
          items={items}
          header={
            <Header
              variant="awsui-h1-sticky"
              counter={`(${allInstances.length})`}
              actions={
                <SpaceBetween size="xs" direction="horizontal">
                  <Button disabled={selectedItems.length === 0}>Edit</Button>
                  <Button disabled={selectedItems.length === 0}>Delete</Button>
                  <Button variant="primary">Create instance</Button>
                </SpaceBetween>
              }
            >
              Instances
            </Header>
          }
          filter={<TextFilter {...filterProps} filteringPlaceholder="Find instances" />}
          pagination={<Pagination {...paginationProps} />}
          preferences={
            <CollectionPreferences
              title="Preferences"
              confirmLabel="Confirm"
              cancelLabel="Cancel"
              preferences={{ pageSize: 20, visibleContent: ['id', 'name', 'state', 'type'] }}
            />
          }
        />
      }
    />
  );
};
```

**列表页关键要素**：
- `contentType="table"` 声明页面类型
- `variant="full-page"` 表格占满内容区
- `stickyHeader={true}` 滚动时保持表头可见
- 操作按钮基于选择状态启用/禁用
- 集成筛选、分页、偏好设置

## 12.2 详情页模板 (Detail Page)

展示单个资源详情的页面结构：

```typescript
import React, { useState } from 'react';
import AppLayout from '@cloudscape-design/components/app-layout';
import ContentLayout from '@cloudscape-design/components/content-layout';
import Container from '@cloudscape-design/components/container';
import Header from '@cloudscape-design/components/header';
import SpaceBetween from '@cloudscape-design/components/space-between';
import KeyValuePairs from '@cloudscape-design/components/key-value-pairs';
import Button from '@cloudscape-design/components/button';
import StatusIndicator from '@cloudscape-design/components/status-indicator';
import Tabs from '@cloudscape-design/components/tabs';
import BreadcrumbGroup from '@cloudscape-design/components/breadcrumb-group';

interface ResourceDetail {
  id: string;
  name: string;
  status: 'active' | 'inactive';
  createdAt: string;
  description: string;
}

const DetailPage: React.FC<{ resource: ResourceDetail }> = ({ resource }) => {
  const [activeTab, setActiveTab] = useState('overview');

  return (
    <AppLayout
      contentType="default"
      breadcrumbs={
        <BreadcrumbGroup items={[
          { text: 'Home', href: '/' },
          { text: 'Resources', href: '/resources' },
          { text: resource.name, href: `/resources/${resource.id}` },
        ]} />
      }
      content={
        <ContentLayout
          header={
            <Header
              variant="h1"
              actions={
                <SpaceBetween size="xs" direction="horizontal">
                  <Button>Edit</Button>
                  <Button>Delete</Button>
                </SpaceBetween>
              }
            >
              {resource.name}
            </Header>
          }
        >
          <SpaceBetween size="l">
            {/* 概览信息 */}
            <Container header={<Header variant="h2">Overview</Header>}>
              <KeyValuePairs
                columns={3}
                items={[
                  { label: 'Resource ID', value: resource.id },
                  { label: 'Status', value: (
                    <StatusIndicator type={resource.status === 'active' ? 'success' : 'stopped'}>
                      {resource.status}
                    </StatusIndicator>
                  )},
                  { label: 'Created', value: resource.createdAt },
                  { label: 'Description', value: resource.description },
                ]}
              />
            </Container>

            {/* 详情标签页 */}
            <Tabs
              activeTabId={activeTab}
              onChange={({ detail }) => setActiveTab(detail.activeTabId)}
              tabs={[
                {
                  id: 'overview',
                  label: 'Overview',
                  content: <OverviewTab resource={resource} />,
                },
                {
                  id: 'settings',
                  label: 'Settings',
                  content: <SettingsTab resource={resource} />,
                },
                {
                  id: 'logs',
                  label: 'Logs',
                  content: <LogsTab resourceId={resource.id} />,
                },
              ]}
            />
          </SpaceBetween>
        </ContentLayout>
      }
    />
  );
};
```

**详情页关键要素**：
- `ContentLayout` 作为内容容器
- `KeyValuePairs` 展示属性信息
- `Tabs` 组织不同维度的详情
- `StatusIndicator` 显示状态

## 12.3 表单页模板 (Form Page)

创建或编辑资源的表单页面：

```typescript
import React, { useState } from 'react';
import AppLayout from '@cloudscape-design/components/app-layout';
import Form from '@cloudscape-design/components/form';
import FormField from '@cloudscape-design/components/form-field';
import Container from '@cloudscape-design/components/container';
import Header from '@cloudscape-design/components/header';
import SpaceBetween from '@cloudscape-design/components/space-between';
import Button from '@cloudscape-design/components/button';
import Input, { InputProps } from '@cloudscape-design/components/input';
import Select, { SelectProps } from '@cloudscape-design/components/select';
import Textarea from '@cloudscape-design/components/textarea';
import Alert from '@cloudscape-design/components/alert';
import BreadcrumbGroup from '@cloudscape-design/components/breadcrumb-group';

interface FormData {
  name: string;
  type: SelectProps.Option | null;
  description: string;
}

const CreateFormPage: React.FC = () => {
  const [formData, setFormData] = useState<FormData>({
    name: '',
    type: null,
    description: '',
  });
  const [loading, setLoading] = useState(false);
  const [errorText, setErrorText] = useState<string | undefined>();
  const [attemptedSubmit, setAttemptedSubmit] = useState(false);

  // 验证规则
  const nameError = attemptedSubmit && !formData.name ? 'Name is required' : undefined;
  const typeError = attemptedSubmit && !formData.type ? 'Type is required' : undefined;

  const handleSubmit = async () => {
    setAttemptedSubmit(true);
    setErrorText(undefined);

    if (!formData.name || !formData.type) {
      return;
    }

    setLoading(true);
    try {
      await createResource(formData);
      // 成功后导航
      navigate('/resources');
    } catch (error) {
      setErrorText('Failed to create resource. Please try again.');
    } finally {
      setLoading(false);
    }
  };

  return (
    <AppLayout
      contentType="form"
      breadcrumbs={
        <BreadcrumbGroup items={[
          { text: 'Home', href: '/' },
          { text: 'Resources', href: '/resources' },
          { text: 'Create resource', href: '/resources/create' },
        ]} />
      }
      content={
        <Form
          header={<Header variant="h1">Create resource</Header>}
          actions={
            <SpaceBetween size="xs" direction="horizontal">
              <Button variant="link" disabled={loading}>Cancel</Button>
              <Button variant="primary" loading={loading} onClick={handleSubmit}>
                Create
              </Button>
            </SpaceBetween>
          }
          errorText={errorText}
        >
          <SpaceBetween size="l">
            {/* 基本信息 */}
            <Container header={<Header variant="h2">Basic information</Header>}>
              <SpaceBetween size="l">
                <FormField
                  label="Name"
                  description="Enter a unique name"
                  constraintText="Maximum 64 characters"
                  errorText={nameError}
                >
                  <Input
                    value={formData.name}
                    onChange={({ detail }) => setFormData({ ...formData, name: detail.value })}
                    disabled={loading}
                    placeholder="Enter name"
                  />
                </FormField>

                <FormField label="Type" errorText={typeError}>
                  <Select
                    selectedOption={formData.type}
                    onChange={({ detail }) => setFormData({ ...formData, type: detail.selectedOption })}
                    options={[
                      { label: 'Type A', value: 'a' },
                      { label: 'Type B', value: 'b' },
                      { label: 'Type C', value: 'c' },
                    ]}
                    placeholder="Select a type"
                    disabled={loading}
                  />
                </FormField>
              </SpaceBetween>
            </Container>

            {/* 可选信息 */}
            <Container header={<Header variant="h2">Additional settings</Header>}>
              <FormField
                label={<span>Description <i>- optional</i></span>}
                description="Describe your resource"
              >
                <Textarea
                  value={formData.description}
                  onChange={({ detail }) => setFormData({ ...formData, description: detail.value })}
                  disabled={loading}
                  rows={4}
                />
              </FormField>
            </Container>
          </SpaceBetween>
        </Form>
      }
    />
  );
};
```

**表单页关键要素**：
- `contentType="form"` 声明页面类型
- `Form` 组件包装，提供 actions 和 errorText
- `FormField` 包装每个输入，提供 label、description、errorText
- 提交前验证和错误显示
- 加载状态禁用所有输入

## 12.4 仪表板页模板 (Dashboard Page)

展示 KPI 和数据概览的仪表板：

```typescript
import React from 'react';
import AppLayout from '@cloudscape-design/components/app-layout';
import Container from '@cloudscape-design/components/container';
import Header from '@cloudscape-design/components/header';
import SpaceBetween from '@cloudscape-design/components/space-between';
import Grid from '@cloudscape-design/components/grid';
import Box from '@cloudscape-design/components/box';
import BarChart from '@cloudscape-design/components/bar-chart';
import PieChart from '@cloudscape-design/components/pie-chart';
import Table from '@cloudscape-design/components/table';

// KPI 卡片组件
const KPICard: React.FC<{ title: string; value: string; trend?: string }> = ({
  title, value, trend
}) => (
  <Container>
    <Box variant="awsui-key-label">{title}</Box>
    <Box fontSize="display-l" fontWeight="bold">{value}</Box>
    {trend && <Box color="text-status-success" fontSize="body-s">{trend}</Box>}
  </Container>
);

const DashboardPage: React.FC = () => {
  return (
    <AppLayout
      contentType="dashboard"
      content={
        <SpaceBetween size="l">
          <Header variant="h1">Dashboard</Header>

          {/* KPI 卡片行 */}
          <Grid
            gridDefinition={[
              { colspan: { default: 12, m: 6, l: 3 } },
              { colspan: { default: 12, m: 6, l: 3 } },
              { colspan: { default: 12, m: 6, l: 3 } },
              { colspan: { default: 12, m: 6, l: 3 } },
            ]}
          >
            <KPICard title="Total Users" value="12,345" trend="+12% from last month" />
            <KPICard title="Active Sessions" value="2,847" />
            <KPICard title="Revenue" value="$45.2K" trend="+8.3%" />
            <KPICard title="Conversion Rate" value="3.45%" />
          </Grid>

          {/* 图表行 */}
          <Grid
            gridDefinition={[
              { colspan: { default: 12, l: 8 } },
              { colspan: { default: 12, l: 4 } },
            ]}
          >
            <Container header={<Header variant="h2">Monthly Revenue</Header>} fitHeight={true}>
              <BarChart
                series={[
                  {
                    title: 'Revenue',
                    type: 'bar',
                    data: [
                      { x: 'Jan', y: 34500 },
                      { x: 'Feb', y: 42300 },
                      { x: 'Mar', y: 38900 },
                      // ...
                    ],
                    valueFormatter: (y) => `$${(y / 1000).toFixed(1)}K`,
                  },
                ]}
                xTitle="Month"
                yTitle="Revenue ($)"
                height={300}
              />
            </Container>

            <Container header={<Header variant="h2">Traffic Sources</Header>} fitHeight={true}>
              <PieChart
                data={[
                  { title: 'Direct', value: 40 },
                  { title: 'Organic', value: 30 },
                  { title: 'Referral', value: 20 },
                  { title: 'Social', value: 10 },
                ]}
                size="medium"
                hideFilter={true}
              />
            </Container>
          </Grid>

          {/* 表格区域 */}
          <Container header={<Header variant="h2">Recent Activity</Header>}>
            <Table
              items={recentActivities}
              columnDefinitions={activityColumns}
              variant="embedded"
            />
          </Container>
        </SpaceBetween>
      }
    />
  );
};
```

**仪表板关键要素**：
- `contentType="dashboard"` 声明页面类型
- `Grid` 实现响应式 KPI 卡片布局
- `fitHeight={true}` 使图表容器等高
- `variant="embedded"` 表格嵌入容器时使用

---

# Part 13: Interaction Patterns

## 13.1 批量操作模式 (Batch Operations)

```typescript
import React, { useState } from 'react';
import Table from '@cloudscape-design/components/table';
import Button from '@cloudscape-design/components/button';
import Header from '@cloudscape-design/components/header';
import SpaceBetween from '@cloudscape-design/components/space-between';
import Modal from '@cloudscape-design/components/modal';
import Box from '@cloudscape-design/components/box';

interface Item {
  id: string;
  name: string;
}

const BatchOperationsTable: React.FC = () => {
  const [selectedItems, setSelectedItems] = useState<Item[]>([]);
  const [showDeleteModal, setShowDeleteModal] = useState(false);
  const [deleting, setDeleting] = useState(false);

  const handleDelete = async () => {
    setDeleting(true);
    try {
      await deleteItems(selectedItems.map(item => item.id));
      setSelectedItems([]);
      // 刷新数据
    } finally {
      setDeleting(false);
      setShowDeleteModal(false);
    }
  };

  return (
    <>
      <Table<Item>
        selectionType="multi"
        selectedItems={selectedItems}
        onSelectionChange={({ detail }) => setSelectedItems(detail.selectedItems)}
        trackBy="id"
        isItemDisabled={(item) => item.id === 'protected-id'} // 禁用特定项
        ariaLabels={{
          selectionGroupLabel: 'Items selection',
          allItemsSelectionLabel: () => 'select all',
          itemSelectionLabel: (data, row) => `select ${row.name}`,
        }}
        header={
          <Header
            counter={selectedItems.length ? `(${selectedItems.length} selected)` : undefined}
            actions={
              <SpaceBetween size="xs" direction="horizontal">
                <Button disabled={selectedItems.length === 0}>Edit</Button>
                <Button
                  disabled={selectedItems.length === 0}
                  onClick={() => setShowDeleteModal(true)}
                >
                  Delete
                </Button>
                <Button variant="primary">Create</Button>
              </SpaceBetween>
            }
          >
            Items
          </Header>
        }
        items={items}
        columnDefinitions={columns}
      />

      {/* 删除确认对话框 */}
      <Modal
        visible={showDeleteModal}
        onDismiss={() => setShowDeleteModal(false)}
        header="Delete items"
        footer={
          <Box float="right">
            <SpaceBetween size="xs" direction="horizontal">
              <Button variant="link" onClick={() => setShowDeleteModal(false)}>
                Cancel
              </Button>
              <Button variant="primary" loading={deleting} onClick={handleDelete}>
                Delete
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        Are you sure you want to delete {selectedItems.length} item(s)?
        This action cannot be undone.
      </Modal>
    </>
  );
};
```

**批量操作关键点**：
- `selectionType="multi"` 启用多选
- `trackBy` 指定唯一标识符
- `isItemDisabled` 禁用特定项目的选择
- Header counter 显示选中数量
- 删除等危险操作使用 Modal 确认

## 13.2 内联编辑模式 (Inline Editing)

```typescript
import React, { useState } from 'react';
import Table, { TableProps } from '@cloudscape-design/components/table';
import Input from '@cloudscape-design/components/input';
import Select from '@cloudscape-design/components/select';

interface DataItem {
  id: string;
  name: string;
  status: string;
}

const InlineEditTable: React.FC = () => {
  const [items, setItems] = useState<DataItem[]>(initialData);

  const columns: TableProps.ColumnDefinition<DataItem>[] = [
    {
      id: 'name',
      header: 'Name',
      cell: (item) => item.name,
      editConfig: {
        ariaLabel: 'Name',
        editIconAriaLabel: 'editable',
        // 验证函数
        validation: (item, value) => {
          if (!value || value.trim() === '') {
            return 'Name is required';
          }
          if (value.length > 50) {
            return 'Name must be less than 50 characters';
          }
        },
        // 编辑时显示的组件
        editingCell: (item, { currentValue, setValue }) => (
          <Input
            autoFocus={true}
            value={currentValue ?? item.name}
            onChange={({ detail }) => setValue(detail.value)}
          />
        ),
      },
    },
    {
      id: 'status',
      header: 'Status',
      cell: (item) => item.status,
      editConfig: {
        ariaLabel: 'Status',
        editIconAriaLabel: 'editable',
        editingCell: (item, { currentValue, setValue }) => (
          <Select
            autoFocus={true}
            selectedOption={currentValue ?? { label: item.status, value: item.status }}
            onChange={({ detail }) => setValue(detail.selectedOption)}
            options={[
              { label: 'Active', value: 'active' },
              { label: 'Inactive', value: 'inactive' },
              { label: 'Pending', value: 'pending' },
            ]}
            expandToViewport={true}
          />
        ),
      },
    },
  ];

  // 提交编辑
  const handleSubmitEdit: TableProps.SubmitEditFunction<DataItem> = async (
    currentItem,
    column,
    newValue
  ) => {
    // 模拟 API 调用
    await new Promise((resolve) => setTimeout(resolve, 500));

    // 更新本地数据
    setItems((prevItems) =>
      prevItems.map((item) =>
        item.id === currentItem.id
          ? { ...item, [column.id as keyof DataItem]: newValue }
          : item
      )
    );
  };

  return (
    <Table<DataItem>
      items={items}
      columnDefinitions={columns}
      submitEdit={handleSubmitEdit}
      ariaLabels={{
        tableLabel: 'Editable table',
      }}
    />
  );
};
```

**内联编辑关键点**：
- 每列通过 `editConfig` 配置编辑行为
- `validation` 函数提供实时验证
- `editingCell` 自定义编辑 UI
- `submitEdit` 处理保存到服务器

## 13.3 搜索和筛选组合 (Search & Filter)

```typescript
import React, { useState } from 'react';
import Table from '@cloudscape-design/components/table';
import PropertyFilter, { PropertyFilterProps } from '@cloudscape-design/components/property-filter';
import { useCollection } from '@cloudscape-design/collection-hooks';

const filteringProperties: PropertyFilterProps.FilteringProperty[] = [
  {
    key: 'name',
    propertyLabel: 'Name',
    groupValuesLabel: 'Name values',
    operators: [':', '!:', '=', '!='],
  },
  {
    key: 'state',
    propertyLabel: 'State',
    groupValuesLabel: 'State values',
    operators: ['=', '!='],
    defaultOperator: '=',
  },
  {
    key: 'createdAt',
    propertyLabel: 'Created',
    groupValuesLabel: 'Created values',
    operators: ['<', '<=', '>', '>='],
  },
];

const FilterableTable: React.FC = () => {
  const { items, propertyFilterProps, collectionProps } = useCollection(allItems, {
    propertyFiltering: {
      filteringProperties,
      empty: (
        <Box textAlign="center" color="inherit">
          <Box variant="strong">No items</Box>
          <Box variant="p">No items to display</Box>
        </Box>
      ),
      noMatch: (
        <Box textAlign="center" color="inherit">
          <Box variant="strong">No matches</Box>
          <Box variant="p" padding={{ bottom: 's' }}>
            We can't find a match
          </Box>
          <Button onClick={() => propertyFilterProps.onChange({ tokens: [], operation: 'and' })}>
            Clear filters
          </Button>
        </Box>
      ),
    },
    sorting: {},
    pagination: { pageSize: 20 },
  });

  return (
    <Table
      {...collectionProps}
      items={items}
      columnDefinitions={columns}
      filter={
        <PropertyFilter
          {...propertyFilterProps}
          i18nStrings={{
            filteringAriaLabel: 'Filter items',
            filteringPlaceholder: 'Filter items by property',
            groupValuesText: 'Values',
            operatorsText: 'Operators',
            clearFiltersText: 'Clear filters',
            applyActionText: 'Apply',
            cancelActionText: 'Cancel',
          }}
          countText={`${items.length} matches`}
          expandToViewport={true}
        />
      }
    />
  );
};
```

---

# Part 14: Empty States, Error Handling & Feedback

## 14.1 空状态设计 (Empty States)

```typescript
import React from 'react';
import Box from '@cloudscape-design/components/box';
import Button from '@cloudscape-design/components/button';
import SpaceBetween from '@cloudscape-design/components/space-between';

// 通用空状态组件
interface EmptyStateProps {
  title: string;
  subtitle: string;
  action?: React.ReactNode;
}

const EmptyState: React.FC<EmptyStateProps> = ({ title, subtitle, action }) => (
  <Box textAlign="center" color="inherit">
    <Box variant="strong" textAlign="center" color="inherit">
      {title}
    </Box>
    <Box variant="p" padding={{ bottom: 's' }} color="inherit">
      {subtitle}
    </Box>
    {action}
  </Box>
);

// 表格空状态
<Table
  items={[]}
  columnDefinitions={columns}
  empty={
    <EmptyState
      title="No resources"
      subtitle="You don't have any resources yet"
      action={<Button variant="primary">Create resource</Button>}
    />
  }
/>

// 筛选无结果状态
const NoMatchState: React.FC<{ onClearFilter: () => void }> = ({ onClearFilter }) => (
  <Box textAlign="center" color="inherit">
    <Box variant="strong">No matches</Box>
    <Box variant="p" padding={{ bottom: 's' }}>
      We couldn't find any matches for your search
    </Box>
    <Button onClick={onClearFilter}>Clear filters</Button>
  </Box>
);

// Cards 空状态
<Cards
  items={[]}
  cardDefinition={cardDefinition}
  empty={
    <EmptyState
      title="No cards"
      subtitle="Start by creating your first item"
      action={<Button>Create item</Button>}
    />
  }
/>
```

## 14.2 加载状态 (Loading States)

```typescript
import React, { useState, useEffect } from 'react';
import Table from '@cloudscape-design/components/table';
import Button from '@cloudscape-design/components/button';
import Spinner from '@cloudscape-design/components/spinner';
import BarChart from '@cloudscape-design/components/bar-chart';

// 表格加载状态
<Table
  items={items}
  columnDefinitions={columns}
  loading={isLoading}
  loadingText="Loading resources..."
/>

// 按钮加载状态
<Button
  variant="primary"
  loading={isSubmitting}
  loadingText="Saving..."
>
  Save
</Button>

// 图表加载状态
<BarChart
  series={chartData}
  statusType={isLoading ? 'loading' : 'finished'}
  loadingText="Loading chart data..."
  errorText="Error loading chart"
  recoveryText="Retry"
  onRecoveryClick={handleRetry}
/>

// 内联加载指示器
{isLoading ? (
  <Spinner size="normal" />
) : (
  <DataContent data={data} />
)}
```

## 14.3 错误边界 (Error Boundary)

```typescript
import React from 'react';
import { ErrorBoundary, ErrorBoundaryProps } from '@cloudscape-design/components';
import Link from '@cloudscape-design/components/link';

// 基础错误边界
<ErrorBoundary
  onError={({ error, errorInfo, errorBoundaryId }) => {
    // 上报到监控系统
    errorTracker.captureException(error, {
      context: { boundaryId: errorBoundaryId, componentStack: errorInfo.componentStack }
    });
  }}
  i18nStrings={{
    headerText: 'Something went wrong',
    descriptionText: 'An unexpected error occurred. Please try refreshing the page.',
    refreshActionText: 'Refresh page',
  }}
>
  <YourComponent />
</ErrorBoundary>

// 带反馈链接的错误边界
<ErrorBoundary
  onError={handleError}
  i18nStrings={{
    headerText: 'Error',
    descriptionText: 'Something went wrong. <Feedback>Report this issue</Feedback>',
    refreshActionText: 'Refresh',
    components: {
      Feedback: ({ children }) => <Link href="/feedback">{children}</Link>,
    },
  }}
>
  <YourComponent />
</ErrorBoundary>

// 嵌套错误边界（细粒度控制）
<ErrorBoundary errorBoundaryId="app-root" onError={globalErrorHandler}>
  <AppLayout
    content={
      <ErrorBoundary errorBoundaryId="content" onError={contentErrorHandler}>
        <MainContent />
      </ErrorBoundary>
    }
    navigation={
      <ErrorBoundary errorBoundaryId="navigation" onError={navErrorHandler}>
        <Navigation />
      </ErrorBoundary>
    }
  />
</ErrorBoundary>
```

## 14.4 Flashbar 通知系统

```typescript
import React, { useState, useCallback, useRef } from 'react';
import AppLayout from '@cloudscape-design/components/app-layout';
import Flashbar, { FlashbarProps } from '@cloudscape-design/components/flashbar';
import Button from '@cloudscape-design/components/button';
import ProgressBar from '@cloudscape-design/components/progress-bar';

// 通知管理 Hook
const useNotifications = () => {
  const [items, setItems] = useState<FlashbarProps.MessageDefinition[]>([]);
  const idCounter = useRef(0);

  const addNotification = useCallback((
    type: FlashbarProps.Type,
    header: string,
    content?: string,
    action?: React.ReactNode
  ) => {
    const id = `notification-${idCounter.current++}`;

    const newItem: FlashbarProps.MessageDefinition = {
      type,
      header,
      content,
      action,
      id,
      dismissible: true,
      onDismiss: () => removeNotification(id),
      ariaRole: type === 'error' ? 'alert' : 'status',
    };

    setItems(prev => [newItem, ...prev]);

    // 非错误通知自动消失
    if (type !== 'error') {
      setTimeout(() => removeNotification(id), 5000);
    }

    return id;
  }, []);

  const removeNotification = useCallback((id: string) => {
    setItems(prev => prev.filter(item => item.id !== id));
  }, []);

  const addSuccess = (header: string, content?: string) =>
    addNotification('success', header, content);

  const addError = (header: string, content?: string, action?: React.ReactNode) =>
    addNotification('error', header, content, action);

  const addWarning = (header: string, content?: string) =>
    addNotification('warning', header, content);

  const addInfo = (header: string, content?: string) =>
    addNotification('info', header, content);

  return { items, addSuccess, addError, addWarning, addInfo, removeNotification };
};

// 使用示例
const App: React.FC = () => {
  const notifications = useNotifications();

  const handleSave = async () => {
    try {
      await saveData();
      notifications.addSuccess('Saved successfully', 'Your changes have been saved');
    } catch (error) {
      notifications.addError(
        'Failed to save',
        error.message,
        <Button onClick={handleSave}>Retry</Button>
      );
    }
  };

  return (
    <AppLayout
      notifications={
        <Flashbar
          items={notifications.items}
          stackItems={true}
          i18nStrings={{
            ariaLabel: 'Notifications',
            notificationBarText: 'Notifications',
            errorIconAriaLabel: 'Error',
            successIconAriaLabel: 'Success',
            warningIconAriaLabel: 'Warning',
            infoIconAriaLabel: 'Info',
            inProgressIconAriaLabel: 'In progress',
          }}
        />
      }
      content={<MainContent onSave={handleSave} />}
    />
  );
};

// 进度通知
const uploadNotification: FlashbarProps.MessageDefinition = {
  type: 'in-progress',
  header: 'Uploading file',
  content: (
    <ProgressBar
      value={uploadProgress}
      label="Upload progress"
      description={`${uploadedBytes} / ${totalBytes}`}
      variant="flash"
    />
  ),
  dismissible: false,
  id: 'upload-progress',
};
```

## 14.5 Alert vs Flashbar 选择指南

```typescript
// Alert: 用于内容相关的、持久的上下文信息
// 场景：表单验证错误、区块内的提示信息

<Container>
  <Alert type="error" header="Validation failed" visible={hasErrors}>
    Please fix the errors below before submitting.
  </Alert>
  <Form>...</Form>
</Container>

<Container>
  <Alert type="info">
    This feature is in beta. Some functionality may change.
  </Alert>
  <Content />
</Container>

// Flashbar: 用于操作反馈、系统级通知
// 场景：保存成功、API 错误、后台任务进度

<AppLayout
  notifications={
    <Flashbar items={[
      { type: 'success', header: 'Instance created', dismissible: true },
      { type: 'error', header: 'Failed to delete', action: <Button>Retry</Button> },
    ]} />
  }
/>
```

| 场景 | 使用组件 | 原因 |
|------|---------|------|
| 表单验证错误 | Alert | 与表单内容相关，需要持久显示 |
| 保存成功 | Flashbar | 操作反馈，可自动消失 |
| API 请求失败 | Flashbar | 系统级错误，需要显眼位置 |
| 功能提示 | Alert | 上下文相关，持久信息 |
| 后台任务进度 | Flashbar | 全局状态，不阻塞内容 |
| 权限警告 | Alert | 持久警告，与内容相关 |

---

# Quick Reference

## Component Selection Guide

| 需求 | 推荐组件 | 备选 |
|-----|---------|-----|
| 应用布局 | AppLayout | - |
| 内容布局 | ContentLayout | Container |
| 数据表格 | Table | Cards |
| 表单 | Form + FormField | - |
| 主按钮 | Button variant="primary" | - |
| 次要按钮 | Button variant="normal" | - |
| 三级按钮 | Button variant="link" | - |
| 页面通知 | Flashbar | - |
| 上下文提示 | Alert | - |
| 确认对话框 | Modal | - |
| 主导航 | SideNavigation | - |
| 内容切换 | Tabs | - |
| 层级导航 | BreadcrumbGroup | - |
| 键值展示 | KeyValuePairs | ColumnLayout |
| 柱状图 | BarChart | - |
| 折线图 | LineChart | - |
| 饼图 | PieChart | - |
| 区域图 | AreaChart | - |
| 混合图 | MixedLineBarChart | - |

## Spacing Quick Reference

| 用途 | SpaceBetween size | Box padding |
|-----|------------------|-------------|
| 表单字段间 | `l` (20px) | - |
| 按钮组间 | `xs` (8px) | - |
| 容器内容 | - | `l` (20px) |
| 紧凑元素 | `xxs` (4px) | `xs` (8px) |
| 大区块间 | `xxl` (32px) | - |

---

**Version**: Cloudscape Design System v3.x
**Documentation**: https://cloudscape.design
