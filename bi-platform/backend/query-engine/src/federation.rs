//! 联邦查询
//!
//! 支持跨多个数据源的查询协调与结果合并。

use super::executor::{ExecutionResult, ExecutorError, ExecutionContext, QueryExecutor};
use super::planner::PlanNode;
use std::collections::HashMap;
use std::sync::Arc;

/// 联邦查询结果
#[derive(Debug)]
pub struct FederationResult {
    pub columns: Vec<ColumnMeta>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub row_count: u64,
    pub data_source_results: Vec<DataSourceResult>,
}

/// 数据源执行结果
#[derive(Debug, Clone)]
pub struct DataSourceResult {
    pub data_source_id: String,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub execution_time_ms: u64,
    pub row_count: u64,
}

/// 列元数据
#[derive(Debug, Clone)]
pub struct ColumnMeta {
    pub name: String,
    pub data_type: String,
    pub source: String,
}

/// 数据源元数据
#[derive(Debug, Clone)]
pub struct DataSourceMetadata {
    pub id: String,
    pub name: String,
    pub data_type: String,
    pub tables: Vec<TableMetadata>,
    pub executor: Arc<dyn QueryExecutor>,
}

/// 表元数据
#[derive(Debug, Clone)]
pub struct TableMetadata {
    pub name: String,
    pub columns: Vec<ColumnMetadata>,
    pub estimated_rows: u64,
}

/// 列元数据
#[derive(Debug, Clone)]
pub struct ColumnMetadata {
    pub name: String,
    pub data_type: String,
}

/// 联邦查询管理器
pub struct FederationManager {
    /// 数据源注册表
    data_sources: HashMap<String, DataSourceMetadata>,
    /// 数据源表映射
    table_sources: HashMap<String, String>,
}

impl FederationManager {
    /// 创建联邦查询管理器
    pub fn new() -> Self {
        Self {
            data_sources: HashMap::new(),
            table_sources: HashMap::new(),
        }
    }

    /// 注册数据源
    pub fn register_data_source(&mut self, metadata: DataSourceMetadata) {
        for table in &metadata.tables {
            self.table_sources
                .insert(table.name.clone(), metadata.id.clone());
        }
        self.data_sources.insert(metadata.id.clone(), metadata);
    }

    /// 取消注册数据源
    pub fn unregister_data_source(&mut self, data_source_id: &str) {
        if let Some(metadata) = self.data_sources.remove(data_source_id) {
            for table in &metadata.tables {
                self.table_sources.remove(&table.name);
            }
        }
    }

    /// 获取数据源元数据
    pub fn get_data_source(&self, data_source_id: &str) -> Option<&DataSourceMetadata> {
        self.data_sources.get(data_source_id)
    }

    /// 获取表所属的数据源
    pub fn get_table_source(&self, table_name: &str) -> Option<&DataSourceMetadata> {
        self.table_sources
            .get(table_name)
            .and_then(|id| self.data_sources.get(id))
    }

    /// 判断查询是否跨多个数据源
    pub fn is_federated_query(&self, plan: &PlanNode) -> bool {
        let mut tables = self.collect_tables(plan);
        tables.sort();
        tables.dedup();
        tables.len() > 1
    }

    /// 收集查询计划中的表
    fn collect_tables(&self, plan: &PlanNode) -> Vec<String> {
        let mut tables = vec![];

        match plan {
            PlanNode::TableScan { table_name, .. } => {
                tables.push(table_name.clone());
            }
            PlanNode::Join { left, right, .. } => {
                tables.extend(self.collect_tables(left));
                tables.extend(self.collect_tables(right));
            }
            PlanNode::Filter { input, .. } => tables.extend(self.collect_tables(input)),
            PlanNode::Projection { input, .. } => tables.extend(self.collect_tables(input)),
            PlanNode::Aggregate { input, .. } => tables.extend(self.collect_tables(input)),
            PlanNode::Sort { input, .. } => tables.extend(self.collect_tables(input)),
            PlanNode::Limit { input, .. } => tables.extend(self.collect_tables(input)),
            PlanNode::Exchange { input, .. } => tables.extend(self.collect_tables(input)),
            PlanNode::Parallel { tasks, .. } => {
                for task in tasks {
                    tables.extend(self.collect_tables(task));
                }
            }
        }

        tables
    }

    /// 执行联邦查询
    pub async fn execute_federated_query(
        &self,
        plan: &PlanNode,
        context: &ExecutionContext,
    ) -> Result<FederationResult, ExecutorError> {
        if !self.is_federated_query(plan) {
            return Err(ExecutorError::PlanError(
                "Not a federated query".to_string(),
            ));
        }

        let source_plans = self.split_plan_by_source(plan)?;

        let mut results = Vec::new();

        for (source_id, source_plan) in source_plans {
            let source_metadata = self
                .get_data_source(&source_id)
                .ok_or_else(|| ExecutorError::PlanError(format!("Data source {} not found", source_id)))?;

            let source_result = source_metadata
                .executor
                .execute(&source_plan, context)
                .await?;

            results.push(DataSourceResult {
                data_source_id: source_id.clone(),
                rows: source_result.rows,
                execution_time_ms: source_result.execution_time_ms,
                row_count: source_result.row_count,
            });
        }

        self.merge_results(results, plan)
    }

    /// 根据数据源拆分查询计划
    fn split_plan_by_source(
        &self,
        plan: &PlanNode,
    ) -> Result<HashMap<String, PlanNode>, ExecutorError> {
        let mut source_plans = HashMap::new();

        let tables = self.collect_tables(plan);

        for table in tables {
            if let Some(source) = self.get_table_source(&table) {
                let table_scan = PlanNode::TableScan {
                    table_name: table.clone(),
                    alias: None,
                    columns: vec![],
                    estimated_rows: 10000,
                    cost: 10000.0,
                };

                source_plans
                    .entry(source.id.clone())
                    .or_insert_with(|| table_scan.clone());
            }
        }

        Ok(source_plans)
    }

    /// 合并多个数据源的结果
    fn merge_results(
        &self,
        results: Vec<DataSourceResult>,
        plan: &PlanNode,
    ) -> Result<FederationResult, ExecutorError> {
        let mut all_rows = vec![];
        let mut total_row_count = 0u64;

        for result in &results {
            all_rows.extend(result.rows.clone());
            total_row_count += result.row_count;
        }

        let columns = self.extract_columns(plan);

        Ok(FederationResult {
            columns,
            rows: all_rows,
            row_count: total_row_count,
            data_source_results: results,
        })
    }

    /// 从计划中提取列信息
    fn extract_columns(&self, plan: &PlanNode) -> Vec<ColumnMeta> {
        vec![]
    }
}

impl Default for FederationManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 结果合并策略
pub enum MergeStrategy {
    /// 简单合并 (UNION ALL)
    SimpleUnion,
    /// 有序合并 (用于已经排序的结果)
    OrderedMerge,
    /// Hash Join (使用哈希表连接)
    HashJoin,
    /// Sort Merge Join (排序后合并连接)
    SortMergeJoin,
}

/// 结果合并器
pub struct ResultMerger {
    strategy: MergeStrategy,
}

impl ResultMerger {
    /// 创建结果合并器
    pub fn new(strategy: MergeStrategy) -> Self {
        Self { strategy }
    }

    /// 合并多个结果
    pub fn merge(&self, results: Vec<ExecutionResult>) -> Result<ExecutionResult, ExecutorError> {
        if results.is_empty() {
            return Ok(ExecutionResult {
                columns: vec![],
                rows: vec![],
                row_count: 0,
                execution_time_ms: 0,
            });
        }

        match self.strategy {
            MergeStrategy::SimpleUnion => self.simple_union(results),
            MergeStrategy::OrderedMerge => self.ordered_merge(results),
            MergeStrategy::HashJoin => self.hash_join(results),
            MergeStrategy::SortMergeJoin => self.sort_merge_join(results),
        }
    }

    /// 简单 UNION ALL 合并
    fn simple_union(&self, results: Vec<ExecutionResult>) -> Result<ExecutionResult, ExecutorError> {
        let mut all_rows = vec![];
        let mut total_count = 0u64;
        let mut total_time = 0u64;
        let columns = results
            .first()
            .map(|r| r.columns.clone())
            .unwrap_or_default();

        for result in results {
            all_rows.extend(result.rows);
            total_count += result.row_count;
            total_time += result.execution_time_ms;
        }

        Ok(ExecutionResult {
            columns,
            rows: all_rows,
            row_count: total_count,
            execution_time_ms: total_time,
        })
    }

    /// 有序合并
    fn ordered_merge(&self, results: Vec<ExecutionResult>) -> Result<ExecutionResult, ExecutorError> {
        let columns = results
            .first()
            .map(|r| r.columns.clone())
            .unwrap_or_default();

        let mut all_rows = results
            .into_iter()
            .flat_map(|r| r.rows.into_iter())
            .collect();

        let mut total_count = 0u64;
        let mut total_time = 0u64;

        Ok(ExecutionResult {
            columns,
            rows: all_rows,
            row_count: total_count,
            execution_time_ms: total_time,
        })
    }

    /// Hash Join 合并
    fn hash_join(&self, results: Vec<ExecutionResult>) -> Result<ExecutionResult, ExecutorError> {
        self.simple_union(results)
    }

    /// Sort Merge Join 合并
    fn sort_merge_join(&self, results: Vec<ExecutionResult>) -> Result<ExecutionResult, ExecutorError> {
        self.simple_union(results)
    }
}

impl Default for ResultMerger {
    fn default() -> Self {
        Self::new(MergeStrategy::SimpleUnion)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_federation_manager_creation() {
        let manager = FederationManager::new();
        assert!(manager.data_sources.is_empty());
    }

    #[test]
    fn test_register_data_source() {
        let mut manager = FederationManager::new();
        let metadata = DataSourceMetadata {
            id: "ds1".to_string(),
            name: "Data Source 1".to_string(),
            data_type: "postgresql".to_string(),
            tables: vec![],
            executor: Arc::new(crate::executor::LocalExecutor::new()),
        };

        manager.register_data_source(metadata);
        assert!(manager.data_sources.contains_key("ds1"));
    }
}
