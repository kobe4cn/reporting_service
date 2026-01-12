//! 查询执行器

use super::models::{SqlGenerator, DataSourceType, SqlStatement};
use super::planner::PlanNode;
use crate::services::query_service::QueryPlan as ServiceQueryPlan;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use tokio::sync::broadcast;
use tokio::time::timeout;

/// 执行器错误
#[derive(Debug, thiserror::Error)]
pub enum ExecutorError {
    #[error("执行超时")]
    Timeout,
    #[error("执行取消")]
    Cancelled,
    #[error("连接错误: {0}")]
    ConnectionError(String),
    #[error("SQL 错误: {0}")]
    SqlError(String),
    #[error("结果过大: {rows} 行超过限制 {limit}")]
    ResultTooLarge { rows: u64, limit: u64 },
    #[error("计划错误: {0}")]
    PlanError(String),
}

/// 执行上下文
pub struct ExecutionContext {
    /// 查询 ID
    pub query_id: String,
    /// 超时 (秒)
    pub timeout_seconds: u32,
    /// 最大返回行数
    pub max_rows: u64,
    /// 取消信号
    pub cancel_signal: broadcast::Receiver<()>,
    /// 数据源类型
    pub data_source_type: DataSourceType,
}

/// 查询执行器 trait
#[async_trait]
pub trait QueryExecutor: Send + Sync + std::fmt::Debug {
    /// 执行查询计划
    async fn execute(
        &self,
        plan: &PlanNode,
        context: &ExecutionContext,
    ) -> Result<ExecutionResult, ExecutorError>;

    /// 获取执行器类型
    fn executor_type(&self) -> &str;
}

/// 执行结果
#[derive(Debug)]
pub struct ExecutionResult {
    pub columns: Vec<ColumnInfo>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub row_count: u64,
    pub execution_time_ms: u64,
}

/// 列信息
#[derive(Debug, Clone)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
}

/// 本地执行器
/// 在应用程序内部执行聚合等操作
#[derive(Debug)]
pub struct LocalExecutor;

impl LocalExecutor {
    pub fn new() -> Self {
        Self
    }

    fn execute_plan_node<'a>(
        &'a self,
        node: &'a PlanNode,
        context: &'a ExecutionContext,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<Vec<serde_json::Value>>, ExecutorError>> + Send + 'a>> {
        Box::pin(async move {
            let result = match node {
                PlanNode::TableScan { .. } => Err(ExecutorError::PlanError(
                    "Local executor cannot execute table scans directly".to_string(),
                )),
                PlanNode::Filter { input, condition, .. } => {
                    let input_rows = self.execute_plan_node(input, context).await?;
                    Ok(self.apply_filter(&input_rows, condition))
                }
                PlanNode::Projection { columns, input, .. } => {
                    let input_rows = self.execute_plan_node(input, context).await?;
                    Ok(self.apply_projection(&input_rows, columns))
                }
                PlanNode::Aggregate {
                    group_by,
                    aggregates,
                    input,
                    ..
                } => {
                    let input_rows = self.execute_plan_node(input, context).await?;
                    Ok(self.apply_aggregation(&input_rows, group_by, aggregates))
                }
                PlanNode::Sort { order_by, input, .. } => {
                    let input_rows = self.execute_plan_node(input, context).await?;
                    Ok(self.apply_sort(&input_rows, order_by))
                }
                PlanNode::Limit { offset, count, input, .. } => {
                    let input_rows = self.execute_plan_node(input, context).await?;
                    Ok(self.apply_limit(&input_rows, *offset, *count))
                }
                _ => Err(ExecutorError::PlanError(
                    "Unsupported plan node type".to_string(),
                )),
            };
            result
        })
    }

    fn apply_filter(
        &self,
        rows: &[Vec<serde_json::Value>],
        condition: &super::models::Expr,
    ) -> Vec<Vec<serde_json::Value>> {
        rows.iter()
            .filter(|row| self.evaluate_condition(row, condition))
            .cloned()
            .collect()
    }

    fn evaluate_condition(
        &self,
        row: &[serde_json::Value],
        condition: &super::models::Expr,
    ) -> bool {
        true
    }

    fn apply_projection(
        &self,
        rows: &[Vec<serde_json::Value>],
        columns: &[super::models::Expr],
    ) -> Vec<Vec<serde_json::Value>> {
        rows.iter().map(|row| row.to_vec()).collect()
    }

    fn apply_aggregation(
        &self,
        rows: &[Vec<serde_json::Value>],
        _group_by: &[super::models::Expr],
        _aggregates: &[super::models::Expr],
    ) -> Vec<Vec<serde_json::Value>> {
        vec![vec![]]
    }

    fn apply_sort(
        &self,
        rows: &[Vec<serde_json::Value>],
        _order_by: &[super::models::OrderBy],
    ) -> Vec<Vec<serde_json::Value>> {
        rows.to_vec()
    }

    fn apply_limit(
        &self,
        rows: &[Vec<serde_json::Value>],
        offset: u64,
        count: u64,
    ) -> Vec<Vec<serde_json::Value>> {
        let start = offset as usize;
        let end = (start + count as usize).min(rows.len());
        if start < rows.len() {
            rows[start..end].to_vec()
        } else {
            vec![]
        }
    }
}

#[async_trait]
impl QueryExecutor for LocalExecutor {
    async fn execute(
        &self,
        plan: &PlanNode,
        context: &ExecutionContext,
    ) -> Result<ExecutionResult, ExecutorError> {
        let start_time = Instant::now();

        let timeout_duration = Duration::from_secs(context.timeout_seconds as u64);
        let result = timeout(timeout_duration, async {
            let mut cancel_rx = context.cancel_signal.resubscribe();
            tokio::select! {
                res = self.execute_plan_node(plan, context) => res,
                _ = cancel_rx.recv() => Err(ExecutorError::Cancelled),
            }
        })
        .await
        .map_err(|_| ExecutorError::Timeout)??;

        let row_count = result.len() as u64;

        if row_count > context.max_rows {
            return Err(ExecutorError::ResultTooLarge {
                rows: row_count,
                limit: context.max_rows,
            });
        }

        let execution_time_ms = start_time.elapsed().as_millis() as u64;

        Ok(ExecutionResult {
            columns: vec![],
            rows: result,
            row_count,
            execution_time_ms,
        })
    }

    fn executor_type(&self) -> &str {
        "local"
    }
}

impl Default for LocalExecutor {
    fn default() -> Self {
        Self::new()
    }
}

/// 远程执行器
/// 将查询推送到数据源执行
#[derive(Debug)]
pub struct RemoteExecutor {
    /// 数据源连接器
    connector_type: String,
}

impl RemoteExecutor {
    pub fn new(connector_type: String) -> Self {
        Self { connector_type }
    }

    async fn execute_remote(
        &self,
        sql: &str,
        context: &ExecutionContext,
    ) -> Result<ExecutionResult, ExecutorError> {
        let start_time = Instant::now();

        let timeout_duration = Duration::from_secs(context.timeout_seconds as u64);
        let mut result = timeout(timeout_duration, async {
            let mut cancel_rx = context.cancel_signal.resubscribe();
            tokio::select! {
                _ = cancel_rx.recv() => Err(ExecutorError::Cancelled),
                res = self.execute_sql(sql) => res,
            }
        })
        .await
        .map_err(|_| ExecutorError::Timeout)??;

        result.execution_time_ms = start_time.elapsed().as_millis() as u64;

        Ok(result)
    }

    async fn execute_sql(&self, sql: &str) -> Result<ExecutionResult, ExecutorError> {
        Err(ExecutorError::PlanError(
            "Remote SQL execution not yet implemented".to_string(),
        ))
    }
}

#[async_trait]
impl QueryExecutor for RemoteExecutor {
    async fn execute(
        &self,
        plan: &PlanNode,
        context: &ExecutionContext,
    ) -> Result<ExecutionResult, ExecutorError> {
        let sql_statement = self.plan_to_sql(plan, context)?;

        let sql = {
            let generator = SqlGenerator::new(context.data_source_type.clone());
            generator.generate(&sql_statement)
        };

        self.execute_remote(&sql, context).await
    }

    fn executor_type(&self) -> &str {
        "remote"
    }
}

impl RemoteExecutor {
    fn plan_to_sql(
        &self,
        plan: &PlanNode,
        _context: &ExecutionContext,
    ) -> Result<SqlStatement, ExecutorError> {
        match plan {
            PlanNode::TableScan { table_name, columns, .. } => {
                Ok(SqlStatement::Select(super::models::SelectStatement {
                    distinct: false,
                    columns: columns
                        .iter()
                        .map(|c| {
                            super::models::SelectItem::Expr(super::models::Expr::Column {
                                name: c.clone(),
                            })
                        })
                        .collect(),
                    from: super::models::TableReference::Table(table_name.clone()),
                    joins: vec![],
                    where_clause: None,
                    group_by: vec![],
                    having: None,
                    order_by: vec![],
                    limit: None,
                    offset: None,
                }))
            }
            _ => Err(ExecutorError::PlanError(
                "Complex plan to SQL conversion not yet implemented".to_string(),
            )),
        }
    }
}

/// 执行器管理器
pub struct ExecutorManager {
    executors: Vec<Arc<dyn QueryExecutor>>,
}

impl ExecutorManager {
    pub fn new() -> Self {
        Self {
            executors: vec![Arc::new(LocalExecutor::new())],
        }
    }

    pub fn with_remote_executor(mut self, connector_type: String) -> Self {
        let remote = Arc::new(RemoteExecutor::new(connector_type));
        self.executors.push(remote);
        self
    }

    /// 选择最适合的执行器
    pub fn select_executor(&self, _plan: &PlanNode) -> Arc<dyn QueryExecutor> {
        if self.executors.len() > 1 {
            self.executors[1].clone()
        } else {
            self.executors.first().unwrap().clone()
        }
    }

    /// 注册执行器
    pub fn register(&mut self, executor: Arc<dyn QueryExecutor>) {
        self.executors.push(executor);
    }
}

impl Default for ExecutorManager {
    fn default() -> Self {
        Self::new()
    }
}

