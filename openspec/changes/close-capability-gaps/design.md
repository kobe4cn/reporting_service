# Design: Close Capability Gaps

## 1. 架构概览

### 1.1 系统架构图

```
┌─────────────────────────────────────────────────────────────────────────┐
│                           Frontend (React/TypeScript)                    │
├─────────────┬─────────────┬─────────────┬─────────────┬────────────────┤
│  Dashboard  │  NLQ Chat   │  SQL Editor │  Modeling   │  Collaboration │
│   Editor    │   Interface │             │   Canvas    │     Panel      │
├─────────────┴─────────────┴─────────────┴─────────────┴────────────────┤
│                         Embedded SDK (React Components)                  │
├─────────────────────────────────────────────────────────────────────────┤
│                         API Gateway (Axum)                               │
├──────────┬──────────┬──────────┬──────────┬──────────┬─────────────────┤
│   Auth   │  NLQ     │  Query   │ Streaming│  Collab  │   Embedding     │
│ Service  │ Service  │  Engine  │ Service  │  Service │   Service       │
├──────────┴──────────┴──────────┴──────────┴──────────┴─────────────────┤
│                    DataSource Connectors Layer                           │
├──────────┬──────────┬──────────┬──────────┬──────────┬─────────────────┤
│PostgreSQL│  MySQL   │ClickHouse│Snowflake │ BigQuery │   SQL Server    │
└──────────┴──────────┴──────────┴──────────┴──────────┴─────────────────┘
```

### 1.2 新增组件概览

| 组件 | 位置 | 职责 |
|------|------|------|
| DataModeler | frontend/src/components/modeling | 可视化 ER 图建模 |
| SQLEditor | frontend/src/components/sql | SQL 查询编辑器 |
| CollaborationPanel | frontend/src/components/collaboration | 协作功能界面 |
| EmbedSDK | frontend/src/sdk | 嵌入式组件 SDK |
| DataGovernanceUI | frontend/src/components/governance | 数据治理界面 |

---

## 2. 数据源连接器设计

### 2.1 连接器架构

```rust
// 连接器 Trait 定义
#[async_trait]
pub trait DataSourceConnector: Send + Sync {
    /// 测试连接
    async fn test_connection(&self) -> Result<ConnectionStatus>;

    /// 获取 Schema 列表
    async fn get_schemas(&self) -> Result<Vec<SchemaInfo>>;

    /// 获取表列表
    async fn get_tables(&self, schema: &str) -> Result<Vec<TableInfo>>;

    /// 获取列信息
    async fn get_columns(&self, schema: &str, table: &str) -> Result<Vec<ColumnInfo>>;

    /// 执行查询
    async fn execute_query(&self, query: &str, params: &QueryParams) -> Result<QueryResult>;

    /// 数据预览
    async fn preview_data(&self, table: &str, limit: u32) -> Result<PreviewResult>;

    /// 获取元数据
    async fn get_metadata(&self) -> Result<DataSourceMetadata>;
}
```

### 2.2 新增连接器实现

#### ClickHouse 连接器
```rust
pub struct ClickHouseConnector {
    client: clickhouse::Client,
    config: ClickHouseConfig,
}

impl ClickHouseConnector {
    // 使用 clickhouse-rs 客户端
    // 支持 HTTP 和 Native 协议
    // 列式数据优化处理
}
```

#### Snowflake 连接器
```rust
pub struct SnowflakeConnector {
    client: snowflake::Client,
    config: SnowflakeConfig,
}

impl SnowflakeConnector {
    // 使用 Snowflake REST API
    // OAuth2 认证
    // Warehouse 自动管理
}
```

#### BigQuery 连接器
```rust
pub struct BigQueryConnector {
    client: gcp_bigquery::Client,
    config: BigQueryConfig,
}

impl BigQueryConnector {
    // 使用 Google Cloud SDK
    // 服务账号认证
    // 支持联邦查询
}
```

---

## 3. 可视化建模设计

### 3.1 数据建模器组件架构

```typescript
// 建模器状态
interface ModelingState {
  tables: TableNode[];
  relationships: RelationshipEdge[];
  calculatedFields: CalculatedField[];
  selectedElement: string | null;
  history: ModelingAction[];
  historyIndex: number;
}

// 表节点
interface TableNode {
  id: string;
  datasetId: string;
  tableName: string;
  alias?: string;
  position: { x: number; y: number };
  fields: FieldDefinition[];
  isExpanded: boolean;
}

// 关系边
interface RelationshipEdge {
  id: string;
  sourceTableId: string;
  sourceFieldId: string;
  targetTableId: string;
  targetFieldId: string;
  type: 'one-to-one' | 'one-to-many' | 'many-to-many';
  joinType: 'inner' | 'left' | 'right' | 'full';
}
```

### 3.2 ER 图编辑器实现

```typescript
// 使用 React Flow 实现拖拽
import ReactFlow, {
  Node,
  Edge,
  useNodesState,
  useEdgesState
} from 'reactflow';

export function DataModeler({ datasetId }: Props) {
  const [nodes, setNodes, onNodesChange] = useNodesState([]);
  const [edges, setEdges, onEdgesChange] = useEdgesState([]);

  // 自定义节点类型
  const nodeTypes = {
    tableNode: TableNodeComponent,
  };

  // 自定义边类型
  const edgeTypes = {
    relationshipEdge: RelationshipEdgeComponent,
  };

  return (
    <ReactFlow
      nodes={nodes}
      edges={edges}
      nodeTypes={nodeTypes}
      edgeTypes={edgeTypes}
      onNodesChange={onNodesChange}
      onEdgesChange={onEdgesChange}
      onConnect={handleConnect}
      fitView
    />
  );
}
```

### 3.3 计算字段编辑器

```typescript
interface CalculatedFieldEditor {
  // Monaco Editor 集成
  expression: string;

  // 表达式验证
  validate(): ValidationResult;

  // 函数自动补全
  getCompletions(position: Position): Completion[];

  // 预览结果
  preview(): Promise<PreviewResult>;
}

// 支持的函数类别
const functionCategories = {
  aggregate: ['SUM', 'AVG', 'COUNT', 'MIN', 'MAX', 'DISTINCT'],
  string: ['CONCAT', 'UPPER', 'LOWER', 'TRIM', 'SUBSTRING'],
  date: ['YEAR', 'MONTH', 'DAY', 'DATEADD', 'DATEDIFF'],
  logic: ['IF', 'CASE', 'COALESCE', 'NULLIF'],
  math: ['ABS', 'ROUND', 'FLOOR', 'CEIL', 'POWER'],
};
```

---

## 4. NLQ/AI 集成设计

### 4.1 端到端流程

```
用户输入 → 前端 NLQ 组件 → API Gateway → NLQ Service → LLM API
                                                 ↓
                                        SQL Generation
                                                 ↓
仪表板展示 ← 前端渲染 ← API Gateway ← Query Engine ← 数据源执行
```

### 4.2 LLM 集成架构

```rust
// LLM 提供商抽象
pub enum LLMProvider {
    OpenAI { api_key: String, model: String },
    Anthropic { api_key: String, model: String },
    Azure { endpoint: String, api_key: String, deployment: String },
    Local { endpoint: String },
}

// NLQ 请求处理
pub async fn process_nlq_request(
    request: NLQRequest,
    context: &DatasetContext,
    llm: &dyn LLMClient,
) -> Result<NLQResponse> {
    // 1. 构建 Prompt
    let prompt = build_text_to_sql_prompt(&request.question, context);

    // 2. 调用 LLM
    let llm_response = llm.chat(prompt).await?;

    // 3. 解析 SQL
    let sql = parse_sql_from_response(&llm_response)?;

    // 4. 验证和优化 SQL
    let optimized_sql = optimize_and_validate(sql, context)?;

    // 5. 执行查询
    let result = execute_query(optimized_sql).await?;

    // 6. 生成可视化建议
    let viz_suggestion = suggest_visualization(&result);

    Ok(NLQResponse {
        sql: optimized_sql,
        result,
        visualization: viz_suggestion,
        explanation: generate_explanation(&request.question, &optimized_sql),
    })
}
```

### 4.3 智能洞察生成

```rust
pub struct InsightGenerator {
    analyzers: Vec<Box<dyn InsightAnalyzer>>,
}

impl InsightGenerator {
    pub async fn generate_insights(
        &self,
        data: &DataFrame,
        context: &AnalysisContext,
    ) -> Vec<SmartInsight> {
        let mut insights = Vec::new();

        // 并行运行所有分析器
        for analyzer in &self.analyzers {
            if let Ok(insight) = analyzer.analyze(data, context).await {
                insights.push(insight);
            }
        }

        // 按重要性排序
        insights.sort_by(|a, b| b.importance.cmp(&a.importance));

        insights
    }
}

// 分析器类型
pub trait InsightAnalyzer: Send + Sync {
    fn analyze(&self, data: &DataFrame, ctx: &AnalysisContext) -> Result<SmartInsight>;
}

// 实现的分析器
pub struct AnomalyDetector;      // 异常检测
pub struct TrendAnalyzer;        // 趋势分析
pub struct CorrelationFinder;    // 相关性发现
pub struct DistributionAnalyzer; // 分布分析
pub struct SeasonalityDetector;  // 季节性检测
```

---

## 5. 协作功能设计

### 5.1 协作组件架构

```typescript
// 协作状态管理
interface CollaborationState {
  shares: ShareInfo[];
  comments: Comment[];
  notifications: Notification[];
  activities: ActivityItem[];
}

// 分享组件
interface ShareDialogProps {
  resourceType: 'dashboard' | 'report' | 'dataset';
  resourceId: string;
  currentShares: ShareInfo[];
  onShare: (config: ShareConfig) => void;
}

// 评论组件
interface CommentThreadProps {
  resourceId: string;
  comments: Comment[];
  onAddComment: (content: string, mentions: string[]) => void;
  onReact: (commentId: string, emoji: string) => void;
}

// 通知中心
interface NotificationCenterProps {
  notifications: Notification[];
  unreadCount: number;
  onMarkRead: (ids: string[]) => void;
  onNotificationClick: (notification: Notification) => void;
}
```

### 5.2 实时协作机制

```typescript
// WebSocket 消息类型
type CollaborationMessage =
  | { type: 'cursor_move'; userId: string; position: Position }
  | { type: 'selection_change'; userId: string; selection: Selection }
  | { type: 'comment_added'; comment: Comment }
  | { type: 'mention'; mentionedBy: string; context: string }
  | { type: 'resource_updated'; resourceId: string; changes: Change[] };

// 实时协作 Hook
function useRealtimeCollaboration(resourceId: string) {
  const [cursors, setCursors] = useState<Map<string, Cursor>>(new Map());
  const [onlineUsers, setOnlineUsers] = useState<User[]>([]);

  useEffect(() => {
    const ws = new WebSocket(`/ws/collaborate/${resourceId}`);

    ws.onmessage = (event) => {
      const message: CollaborationMessage = JSON.parse(event.data);
      handleMessage(message);
    };

    return () => ws.close();
  }, [resourceId]);

  return { cursors, onlineUsers, sendMessage };
}
```

---

## 6. 嵌入式 SDK 设计

### 6.1 SDK 架构

```typescript
// SDK 入口
export class InsightFlowSDK {
  private config: SDKConfig;
  private auth: AuthManager;
  private themes: ThemeManager;

  constructor(config: SDKConfig) {
    this.config = config;
    this.auth = new AuthManager(config.token);
    this.themes = new ThemeManager(config.theme);
  }

  // 嵌入仪表板
  embedDashboard(
    containerId: string,
    dashboardId: string,
    options?: EmbedOptions
  ): EmbeddedDashboard;

  // 嵌入单个图表
  embedChart(
    containerId: string,
    chartConfig: ChartConfig,
    options?: EmbedOptions
  ): EmbeddedChart;

  // 嵌入筛选器
  embedFilter(
    containerId: string,
    filterConfig: FilterConfig
  ): EmbeddedFilter;
}
```

### 6.2 嵌入组件

```typescript
// 嵌入式仪表板组件
export function EmbeddedDashboard({
  dashboardId,
  token,
  theme,
  filters,
  onInteraction,
}: EmbeddedDashboardProps) {
  const { dashboard, loading, error } = useDashboard(dashboardId, token);

  return (
    <ThemeProvider theme={theme}>
      <DashboardContainer>
        {loading && <LoadingSpinner />}
        {error && <ErrorDisplay error={error} />}
        {dashboard && (
          <DashboardRenderer
            dashboard={dashboard}
            filters={filters}
            onWidgetClick={onInteraction}
          />
        )}
      </DashboardContainer>
    </ThemeProvider>
  );
}

// SDK 配置
interface SDKConfig {
  apiEndpoint: string;
  token: string;
  theme?: 'light' | 'dark' | CustomTheme;
  locale?: string;
  features?: {
    drillDown?: boolean;
    export?: boolean;
    filter?: boolean;
    fullscreen?: boolean;
  };
}
```

### 6.3 安全机制

```rust
// JWT Token 验证
pub struct EmbedTokenClaims {
    pub sub: String,           // 租户 ID
    pub aud: String,           // 应用 ID
    pub resource: String,      // 资源 ID
    pub permissions: Vec<String>,
    pub exp: i64,
    pub iat: i64,
    pub allowed_domains: Vec<String>,
}

// 域名白名单验证
pub fn validate_embed_request(
    token: &str,
    origin: &str,
    resource_id: &str,
) -> Result<EmbedSession> {
    let claims = decode_token(token)?;

    // 验证域名
    if !claims.allowed_domains.iter().any(|d| origin.ends_with(d)) {
        return Err(EmbedError::DomainNotAllowed);
    }

    // 验证资源访问权限
    if claims.resource != resource_id && claims.resource != "*" {
        return Err(EmbedError::ResourceNotAllowed);
    }

    Ok(EmbedSession::new(claims))
}
```

---

## 7. SQL 编辑器设计

### 7.1 编辑器组件

```typescript
// SQL 编辑器组件
export function SQLEditor({
  datasetId,
  initialQuery,
  onExecute,
  onSave,
}: SQLEditorProps) {
  const editorRef = useRef<monaco.editor.IStandaloneCodeEditor>();
  const { schema, tables, columns } = useDatasetSchema(datasetId);

  // 配置自动补全
  useEffect(() => {
    const provider = monaco.languages.registerCompletionItemProvider('sql', {
      provideCompletionItems: (model, position) => {
        return generateSQLCompletions(model, position, schema);
      },
    });

    return () => provider.dispose();
  }, [schema]);

  return (
    <Container>
      <Toolbar>
        <Button onClick={handleExecute}>执行 (Ctrl+Enter)</Button>
        <Button onClick={handleFormat}>格式化</Button>
        <Button onClick={handleExplain}>查看执行计划</Button>
        <Button onClick={onSave}>保存查询</Button>
      </Toolbar>

      <EditorContainer>
        <MonacoEditor
          ref={editorRef}
          language="sql"
          theme="vs-dark"
          options={editorOptions}
          onMount={handleEditorMount}
        />
      </EditorContainer>

      <SchemaExplorer schema={schema} onTableClick={insertTableName} />

      <ResultsPanel results={queryResults} />
    </Container>
  );
}
```

### 7.2 查询执行流程

```typescript
// 查询执行 Hook
function useQueryExecution(datasetId: string) {
  const [status, setStatus] = useState<'idle' | 'running' | 'success' | 'error'>('idle');
  const [results, setResults] = useState<QueryResult | null>(null);
  const [executionPlan, setExecutionPlan] = useState<ExecutionPlan | null>(null);

  const execute = async (sql: string) => {
    setStatus('running');

    try {
      // 语法验证
      const validation = await queryService.validateQuery(sql);
      if (!validation.valid) {
        throw new Error(validation.errors.join('\n'));
      }

      // 执行查询
      const result = await queryService.executeSQL(datasetId, sql);
      setResults(result);
      setStatus('success');

      // 保存到历史
      await queryService.saveToHistory(sql, result);
    } catch (error) {
      setStatus('error');
      throw error;
    }
  };

  const explain = async (sql: string) => {
    const plan = await queryService.explainQuery(sql);
    setExecutionPlan(plan);
  };

  return { status, results, executionPlan, execute, explain };
}
```

---

## 8. 实时流处理设计

### 8.1 流处理架构

```rust
// 流定义
pub struct StreamDefinition {
    pub id: String,
    pub name: String,
    pub source: StreamSource,
    pub processing: ProcessingPipeline,
    pub sinks: Vec<StreamSink>,
    pub config: StreamConfig,
}

// 事件源
pub enum StreamSource {
    Kafka { brokers: Vec<String>, topic: String, group_id: String },
    WebSocket { url: String },
    HTTP { endpoint: String, interval: Duration },
    Database { connection: String, query: String, interval: Duration },
}

// 处理管道
pub struct ProcessingPipeline {
    pub steps: Vec<ProcessingStep>,
}

pub enum ProcessingStep {
    Filter { condition: String },
    Map { expression: String },
    Aggregate { window: WindowSpec, aggregations: Vec<Aggregation> },
    Join { stream_id: String, key: String, window: Duration },
    Deduplicate { key: String, window: Duration },
}

// 窗口规格
pub enum WindowSpec {
    Tumbling { size: Duration },
    Sliding { size: Duration, slide: Duration },
    Session { gap: Duration },
}
```

### 8.2 Kafka 集成

```rust
// Kafka 消费者
pub struct KafkaStreamSource {
    consumer: StreamConsumer<DefaultConsumerContext>,
    config: KafkaConfig,
}

impl KafkaStreamSource {
    pub async fn consume(&self) -> impl Stream<Item = StreamEvent> {
        self.consumer
            .stream()
            .map(|result| {
                match result {
                    Ok(message) => StreamEvent::Data(parse_message(message)),
                    Err(e) => StreamEvent::Error(e.into()),
                }
            })
    }
}

// 流处理引擎
pub struct StreamProcessor {
    sources: HashMap<String, Box<dyn StreamSource>>,
    pipelines: HashMap<String, ProcessingPipeline>,
    sinks: HashMap<String, Box<dyn StreamSink>>,
}

impl StreamProcessor {
    pub async fn run(&mut self, definition: StreamDefinition) -> Result<()> {
        let source = self.sources.get(&definition.source.id())?;
        let pipeline = &definition.processing;

        let mut stream = source.consume().await;

        while let Some(event) = stream.next().await {
            // 应用处理管道
            let processed = pipeline.process(event)?;

            // 发送到所有 Sink
            for sink in &definition.sinks {
                sink.emit(processed.clone()).await?;
            }
        }

        Ok(())
    }
}
```

---

## 9. 数据治理 UI 设计

### 9.1 数据目录界面

```typescript
// 数据目录组件
export function DataCatalog() {
  const [searchQuery, setSearchQuery] = useState('');
  const [filters, setFilters] = useState<CatalogFilters>({});
  const { items, loading } = useCatalogSearch(searchQuery, filters);

  return (
    <Container>
      <Header>
        <SearchInput
          value={searchQuery}
          onChange={setSearchQuery}
          placeholder="搜索数据资产..."
        />
        <FilterPanel filters={filters} onChange={setFilters} />
      </Header>

      <CatalogGrid>
        {items.map(item => (
          <CatalogCard key={item.id} item={item}>
            <CardHeader>
              <AssetIcon type={item.type} />
              <Title>{item.name}</Title>
              <QualityBadge score={item.qualityScore} />
            </CardHeader>
            <CardBody>
              <Description>{item.description}</Description>
              <Tags tags={item.tags} />
              <Lineage upstream={item.upstreamCount} downstream={item.downstreamCount} />
            </CardBody>
          </CatalogCard>
        ))}
      </CatalogGrid>
    </Container>
  );
}
```

### 9.2 血缘可视化

```typescript
// 数据血缘图
export function LineageGraph({ assetId }: LineageGraphProps) {
  const { nodes, edges, loading } = useLineage(assetId);

  // 使用 D3.js 或 React Flow 渲染
  return (
    <LineageContainer>
      <Controls>
        <DepthSelector onChange={setDepth} />
        <DirectionToggle value={direction} onChange={setDirection} />
        <LayoutSelector value={layout} onChange={setLayout} />
      </Controls>

      <GraphCanvas>
        <LineageNodes nodes={nodes} />
        <LineageEdges edges={edges} />
        <ImpactHighlight impactedNodes={impactedNodes} />
      </GraphCanvas>

      <DetailPanel selectedNode={selectedNode}>
        <NodeInfo node={selectedNode} />
        <TransformationDetails transforms={selectedNode?.transforms} />
        <QualityMetrics metrics={selectedNode?.quality} />
      </DetailPanel>
    </LineageContainer>
  );
}
```

### 9.3 数据质量仪表板

```typescript
// 数据质量仪表板
export function DataQualityDashboard() {
  const { overallScore, dimensions, issues, trends } = useDataQuality();

  return (
    <DashboardLayout>
      {/* 整体评分 */}
      <ScoreCard>
        <GaugeChart value={overallScore} max={100} />
        <TrendIndicator trend={trends.overall} />
      </ScoreCard>

      {/* 6 维度评分 */}
      <DimensionCards>
        {dimensions.map(dim => (
          <DimensionCard key={dim.name}>
            <DimensionName>{dim.name}</DimensionName>
            <Score>{dim.score}%</Score>
            <Sparkline data={dim.history} />
          </DimensionCard>
        ))}
      </DimensionCards>

      {/* 问题列表 */}
      <IssuesPanel>
        <IssueTable issues={issues}>
          <Column field="severity" />
          <Column field="asset" />
          <Column field="rule" />
          <Column field="description" />
          <Column field="detected" />
          <Column field="actions" />
        </IssueTable>
      </IssuesPanel>

      {/* 规则执行历史 */}
      <RuleExecutionHistory />
    </DashboardLayout>
  );
}
```

---

## 10. 性能考量

### 10.1 前端优化

- **代码分割**: 按路由和功能模块分割
- **虚拟滚动**: 大数据表格使用虚拟化
- **懒加载**: 图表按需加载
- **缓存**: React Query 缓存 + IndexedDB

### 10.2 后端优化

- **查询缓存**: 多级缓存策略
- **连接池**: 数据源连接池管理
- **异步处理**: 长查询异步执行
- **批量操作**: 批量 API 支持

### 10.3 实时流优化

- **背压控制**: 自动限流机制
- **批量处理**: 事件批量聚合
- **检查点**: 故障恢复机制

---

## 11. 安全设计

### 11.1 认证与授权

- JWT Token 认证
- OAuth2/OIDC 集成
- RBAC 权限模型
- 行列级安全 (RLS/CLS)

### 11.2 数据安全

- 传输加密 (TLS 1.3)
- 静态加密 (AES-256)
- 数据脱敏
- 审计日志

### 11.3 嵌入式安全

- 域名白名单
- Token 过期和轮换
- CORS 配置
- CSP 头设置
