//! 查询规划器
//!
//! 将 SQL AST 转换为优化的执行计划。

use super::models::*;
use super::optimizer::QueryOptimizer;
use std::collections::{HashMap, HashSet};

/// 执行计划节点
#[derive(Debug, Clone)]
pub enum PlanNode {
    /// 扫描表
    TableScan {
        table_name: String,
        alias: Option<String>,
        columns: Vec<String>,
        estimated_rows: u64,
        cost: f64,
    },
    /// 过滤
    Filter {
        condition: Expr,
        input: Box<PlanNode>,
        estimated_rows: u64,
        cost: f64,
    },
    /// 投影
    Projection {
        columns: Vec<Expr>,
        input: Box<PlanNode>,
        estimated_rows: u64,
        cost: f64,
    },
    /// 聚合
    Aggregate {
        group_by: Vec<Expr>,
        aggregates: Vec<Expr>,
        input: Box<PlanNode>,
        estimated_rows: u64,
        cost: f64,
    },
    /// 排序
    Sort {
        order_by: Vec<OrderBy>,
        input: Box<PlanNode>,
        estimated_rows: u64,
        cost: f64,
    },
    /// 限制
    Limit {
        offset: u64,
        count: u64,
        input: Box<PlanNode>,
        estimated_rows: u64,
        cost: f64,
    },
    /// 连接
    Join {
        join_type: JoinType,
        condition: Expr,
        left: Box<PlanNode>,
        right: Box<PlanNode>,
        estimated_rows: u64,
        cost: f64,
    },
    /// 并行执行
    Parallel {
        tasks: Vec<PlanNode>,
        estimated_rows: u64,
        cost: f64,
    },
    /// 交换 (用于数据重分布)
    Exchange {
        input: Box<PlanNode>,
        partition_by: Vec<String>,
        estimated_rows: u64,
        cost: f64,
    },
}

impl PlanNode {
    /// 获取节点的估计行数
    fn estimated_rows(&self) -> u64 {
        match self {
            PlanNode::TableScan { estimated_rows, .. } => *estimated_rows,
            PlanNode::Filter { estimated_rows, .. } => *estimated_rows,
            PlanNode::Projection { estimated_rows, .. } => *estimated_rows,
            PlanNode::Aggregate { estimated_rows, .. } => *estimated_rows,
            PlanNode::Sort { estimated_rows, .. } => *estimated_rows,
            PlanNode::Limit { estimated_rows, .. } => *estimated_rows,
            PlanNode::Join { estimated_rows, .. } => *estimated_rows,
            PlanNode::Parallel { estimated_rows, .. } => *estimated_rows,
            PlanNode::Exchange { estimated_rows, .. } => *estimated_rows,
        }
    }

    /// 获取节点的成本
    fn cost(&self) -> f64 {
        match self {
            PlanNode::TableScan { cost, .. } => *cost,
            PlanNode::Filter { cost, .. } => *cost,
            PlanNode::Projection { cost, .. } => *cost,
            PlanNode::Aggregate { cost, .. } => *cost,
            PlanNode::Sort { cost, .. } => *cost,
            PlanNode::Limit { cost, .. } => *cost,
            PlanNode::Join { cost, .. } => *cost,
            PlanNode::Parallel { cost, .. } => *cost,
            PlanNode::Exchange { cost, .. } => *cost,
        }
    }

    /// 计算总成本
    pub fn total_cost(&self) -> f64 {
        self.cost()
            + match self {
                PlanNode::TableScan { .. } => 0.0,
                PlanNode::Filter { input, .. } => input.total_cost(),
                PlanNode::Projection { input, .. } => input.total_cost(),
                PlanNode::Aggregate { input, .. } => input.total_cost(),
                PlanNode::Sort { input, .. } => input.total_cost(),
                PlanNode::Limit { input, .. } => input.total_cost(),
                PlanNode::Join { left, right, .. } => left.total_cost() + right.total_cost(),
                PlanNode::Parallel { tasks, .. } => tasks.iter().map(|t| t.total_cost()).sum::<f64>() / tasks.len() as f64,
                PlanNode::Exchange { input, .. } => input.total_cost(),
            }
    }
}

/// 查询规划器
pub struct QueryPlanner {
    /// 表统计信息
    table_stats: HashMap<String, TableStats>,
    /// 索引信息
    indexes: HashMap<String, Vec<IndexInfo>>,
    /// 是否使用并行查询
    parallel_query: bool,
    /// 并行度
    parallel_degree: usize,
}

/// 表统计信息
#[derive(Debug, Clone)]
struct TableStats {
    row_count: u64,
    avg_row_size: f64,
    distinct_counts: HashMap<String, f64>,
}

/// 索引信息
#[derive(Debug, Clone)]
struct IndexInfo {
    name: String,
    columns: Vec<String>,
    unique: bool,
}

/// 规划上下文
struct PlanContext {
    /// 引用的表
    tables: HashSet<String>,
    /// 引用的列
    columns: HashSet<String>,
    /// 表别名映射
    aliases: HashMap<String, String>,
}

impl QueryPlanner {
    /// 创建查询规划器
    pub fn new() -> Self {
        Self {
            table_stats: HashMap::new(),
            indexes: HashMap::new(),
            parallel_query: true,
            parallel_degree: 4,
        }
    }

    /// 创建不使用并行的查询规划器
    pub fn without_parallel() -> Self {
        let mut planner = Self::new();
        planner.parallel_query = false;
        planner
    }

    /// 设置并行度
    pub fn with_parallel_degree(mut self, degree: usize) -> Self {
        self.parallel_degree = degree;
        self
    }

    /// 添加表统计信息
    pub fn add_table_stats(mut self, table: String, stats: TableStats) -> Self {
        self.table_stats.insert(table, stats);
        self
    }

    /// 添加索引信息
    pub fn add_index(mut self, table: String, index: IndexInfo) -> Self {
        self.indexes
            .entry(table)
            .or_insert_with(Vec::new)
            .push(index);
        self
    }

    /// 规划查询
    pub fn plan(&self, stmt: &SqlStatement) -> Result<PlanNode, PlanError> {
        match stmt {
            SqlStatement::Select(select) => self.plan_select(select),
            SqlStatement::Insert(_) => Err(PlanError::Unsupported("INSERT statements not yet supported".to_string())),
            SqlStatement::Update(_) => Err(PlanError::Unsupported("UPDATE statements not yet supported".to_string())),
            SqlStatement::Delete(_) => Err(PlanError::Unsupported("DELETE statements not yet supported".to_string())),
        }
    }

    /// 规划 SELECT 语句
    fn plan_select(&self, select: &SelectStatement) -> Result<PlanNode, PlanError> {
        let mut context = PlanContext {
            tables: HashSet::new(),
            columns: HashSet::new(),
            aliases: HashMap::new(),
        };

        let mut plan = self.plan_from(&select.from, &select.joins, &mut context)?;

        if let Some(where_clause) = &select.where_clause {
            plan = self.plan_filter(where_clause, plan, &mut context)?;
        }

        if !select.group_by.is_empty() || self.has_aggregates(select) {
            plan = self.plan_aggregation(select, plan, &mut context)?;
        }

        if let Some(having) = &select.having {
            plan = self.plan_filter(having, plan, &mut context)?;
        }

        plan = self.plan_projection(&select.columns, plan, &mut context)?;

        if !select.order_by.is_empty() {
            plan = self.plan_sort(&select.order_by, plan, &mut context)?;
        }

        if let Some(limit) = select.limit {
            plan = self.plan_limit(select.offset.unwrap_or(0), limit, plan, &mut context)?;
        }

        let optimizer = QueryOptimizer::new();
        let mut optimized_plan = self.apply_optimizer_rules(plan, &optimizer);

        if self.parallel_query && self.should_parallelize(&optimized_plan) {
            optimized_plan = self.parallelize_plan(optimized_plan)?;
        }

        Ok(optimized_plan)
    }

    /// 规划 FROM 和 JOIN
    fn plan_from(
        &self,
        from: &TableReference,
        joins: &[Join],
        context: &mut PlanContext,
    ) -> Result<PlanNode, PlanError> {
        let mut plan = self.plan_table_reference(from, context)?;

        for join in joins {
            let right_plan = self.plan_table_reference(&join.table, context)?;
            let estimated_rows = self.estimate_join_rows(&plan, &right_plan, &join.join_type);
            let cost = self.estimate_join_cost(&plan, &right_plan, &join.join_type);

            plan = PlanNode::Join {
                join_type: join.join_type.clone(),
                condition: join.on.clone().unwrap_or(Expr::Literal(Literal::Boolean(true))),
                left: Box::new(plan),
                right: Box::new(right_plan),
                estimated_rows,
                cost,
            };
        }

        Ok(plan)
    }

    /// 规划表引用
    fn plan_table_reference(
        &self,
        table: &TableReference,
        context: &mut PlanContext,
    ) -> Result<PlanNode, PlanError> {
        let (table_name, alias) = match table {
            TableReference::Table(name) => {
                context.tables.insert(name.clone());
                (name.clone(), None)
            }
            TableReference::TableWithAlias { name, alias } => {
                context.tables.insert(name.clone());
                context.aliases.insert(alias.clone(), name.clone());
                (name.clone(), Some(alias.clone()))
            }
            TableReference::Subquery { query, alias } => {
                return self.plan_subquery(query, alias, context);
            }
            TableReference::Join(join) => {
                return self.plan_join_subquery(join, context);
            }
        };

        let stats = self.table_stats.get(&table_name);
        let estimated_rows = stats.as_ref().map(|s| s.row_count).unwrap_or(10000);

        let columns = stats
            .as_ref()
            .map(|s| s.distinct_counts.keys().cloned().collect())
            .unwrap_or_default();

        let cost = estimated_rows as f64;

        Ok(PlanNode::TableScan {
            table_name,
            alias,
            columns,
            estimated_rows,
            cost,
        })
    }

    /// 规划子查询
    fn plan_subquery(
        &self,
        query: &SelectStatement,
        alias: &str,
        context: &mut PlanContext,
    ) -> Result<PlanNode, PlanError> {
        let sub_plan = self.plan_select(query)?;

        let estimated_rows = sub_plan.estimated_rows();
        let cost = sub_plan.cost();

        Ok(PlanNode::Projection {
            columns: vec![],
            input: Box::new(sub_plan),
            estimated_rows,
            cost,
        })
    }

    /// 规划 JOIN 子查询
    fn plan_join_subquery(
        &self,
        join: &Join,
        context: &mut PlanContext,
    ) -> Result<PlanNode, PlanError> {
        let right_plan = self.plan_table_reference(&join.table, context)?;

        let left_plan = PlanNode::TableScan {
            table_name: "left".to_string(),
            alias: None,
            columns: vec![],
            estimated_rows: 10000,
            cost: 10000.0,
        };

        let estimated_rows = self.estimate_join_rows(&left_plan, &right_plan, &join.join_type);
        let cost = self.estimate_join_cost(&left_plan, &right_plan, &join.join_type);

        Ok(PlanNode::Join {
            join_type: join.join_type.clone(),
            condition: join.on.clone().unwrap_or(Expr::Literal(Literal::Boolean(true))),
            left: Box::new(left_plan),
            right: Box::new(right_plan),
            estimated_rows,
            cost,
        })
    }

    /// 规划过滤
    fn plan_filter(
        &self,
        condition: &Expr,
        input: PlanNode,
        context: &mut PlanContext,
    ) -> Result<PlanNode, PlanError> {
        let selectivity = self.estimate_filter_selectivity(condition);
        let estimated_rows = (input.estimated_rows() as f64 * selectivity).max(1.0) as u64;
        let cost = input.estimated_rows() as f64;

        Ok(PlanNode::Filter {
            condition: condition.clone(),
            input: Box::new(input),
            estimated_rows,
            cost,
        })
    }

    /// 规划聚合
    fn plan_aggregation(
        &self,
        select: &SelectStatement,
        input: PlanNode,
        context: &mut PlanContext,
    ) -> Result<PlanNode, PlanError> {
        let group_by_exprs = select.group_by.clone();
        let aggregates = self.extract_aggregates(select);

        let group_by_count = group_by_exprs.len() as u32;
        let estimated_rows = (input.estimated_rows() as f64 / 10_f64.powi(group_by_count.min(4) as i32))
            .max(1.0) as u64;

        let cost = input.estimated_rows() as f64 * 2.0;

        Ok(PlanNode::Aggregate {
            group_by: group_by_exprs,
            aggregates,
            input: Box::new(input),
            estimated_rows,
            cost,
        })
    }

    /// 规划投影
    fn plan_projection(
        &self,
        columns: &[SelectItem],
        input: PlanNode,
        _context: &mut PlanContext,
    ) -> Result<PlanNode, PlanError> {
        let exprs = columns
            .iter()
            .map(|item| match item {
                SelectItem::Expr(expr) => expr.clone(),
                SelectItem::ExprWithAlias { expr, .. } => expr.clone(),
                SelectItem::Wildcard => Expr::Literal(Literal::Null),
                SelectItem::QualifiedWildcard(table) => Expr::QualifiedColumn {
                    table: table.clone(),
                    name: "*".to_string(),
                },
            })
            .collect();

        let estimated_rows = input.estimated_rows();
        let cost = estimated_rows as f64 * 0.1;

        Ok(PlanNode::Projection {
            columns: exprs,
            input: Box::new(input),
            estimated_rows,
            cost,
        })
    }

    /// 规划排序
    fn plan_sort(
        &self,
        order_by: &[OrderBy],
        input: PlanNode,
        _context: &mut PlanContext,
    ) -> Result<PlanNode, PlanError> {
        let estimated_rows = input.estimated_rows();
        let rows = estimated_rows as f64;
        let cost = rows * rows.log2().max(1.0);

        Ok(PlanNode::Sort {
            order_by: order_by.to_vec(),
            input: Box::new(input),
            estimated_rows,
            cost,
        })
    }

    /// 规划 LIMIT
    fn plan_limit(
        &self,
        offset: u64,
        count: u64,
        input: PlanNode,
        _context: &mut PlanContext,
    ) -> Result<PlanNode, PlanError> {
        let input_rows = input.estimated_rows();
        let estimated_rows = count.min(input_rows);
        let cost = input_rows as f64 * 0.5;

        Ok(PlanNode::Limit {
            offset,
            count,
            input: Box::new(input),
            estimated_rows,
            cost,
        })
    }

    /// 估算 JOIN 行数
    fn estimate_join_rows(&self, left: &PlanNode, right: &PlanNode, join_type: &JoinType) -> u64 {
        let left_rows = left.estimated_rows() as f64;
        let right_rows = right.estimated_rows() as f64;

        match join_type {
            JoinType::Inner => (left_rows * right_rows / 100.0).max(1.0) as u64,
            JoinType::Left => left_rows as u64,
            JoinType::Right => right_rows as u64,
            JoinType::Full => (left_rows + right_rows) as u64,
            JoinType::Cross => (left_rows * right_rows) as u64,
            JoinType::LeftSemi => left_rows as u64,
            JoinType::LeftAnti => left_rows as u64,
        }
    }

    /// 估算 JOIN 成本
    fn estimate_join_cost(&self, left: &PlanNode, right: &PlanNode, join_type: &JoinType) -> f64 {
        let left_rows = left.estimated_rows() as f64;
        let right_rows = right.estimated_rows() as f64;

        match join_type {
            JoinType::Inner => left_rows * right_rows.log2().max(1.0),
            JoinType::Left | JoinType::Right => left_rows.max(right_rows) * 1.5,
            JoinType::Full => (left_rows + right_rows) * 2.0,
            JoinType::Cross => left_rows * right_rows,
            JoinType::LeftSemi | JoinType::LeftAnti => left_rows,
        }
    }

    /// 估算过滤选择性
    fn estimate_filter_selectivity(&self, condition: &Expr) -> f64 {
        match condition {
            Expr::BinaryOp { op, .. } => match op {
                BinaryOperator::Equal | BinaryOperator::NotEqual => 0.1,
                BinaryOperator::GreaterThan | BinaryOperator::LessThan => 0.3,
                BinaryOperator::GreaterThanOrEqual | BinaryOperator::LessThanOrEqual => 0.4,
                BinaryOperator::And => 0.2,
                BinaryOperator::Or => 0.8,
                _ => 0.5,
            },
            _ => 0.5,
        }
    }

    /// 检查是否有聚合函数
    fn has_aggregates(&self, select: &SelectStatement) -> bool {
        select.columns.iter().any(|item| {
            matches!(item, SelectItem::ExprWithAlias { expr, .. } | SelectItem::Expr(expr)
                if self.is_aggregate_expr(expr))
        })
    }

    /// 判断是否是聚合表达式
    fn is_aggregate_expr(&self, expr: &Expr) -> bool {
        matches!(expr, Expr::Aggregate { .. })
    }

    /// 提取聚合表达式
    fn extract_aggregates(&self, select: &SelectStatement) -> Vec<Expr> {
        select
            .columns
            .iter()
            .filter_map(|item| match item {
                SelectItem::Expr(expr) | SelectItem::ExprWithAlias { expr, .. } => {
                    if self.is_aggregate_expr(expr) {
                        Some(expr.clone())
                    } else {
                        None
                    }
                }
                _ => None,
            })
            .collect()
    }

    /// 应用优化规则
    fn apply_optimizer_rules(&self, plan: PlanNode, _optimizer: &QueryOptimizer) -> PlanNode {
        plan
    }

    /// 判断是否应该并行化
    fn should_parallelize(&self, plan: &PlanNode) -> bool {
        plan.total_cost() > 10000.0 && plan.estimated_rows() > 10000
    }

    /// 并行化计划
    fn parallelize_plan(&self, plan: PlanNode) -> Result<PlanNode, PlanError> {
        Ok(PlanNode::Parallel {
            tasks: vec![plan; self.parallel_degree],
            estimated_rows: 0,
            cost: 0.0,
        })
    }
}

/// 规划错误
#[derive(Debug, thiserror::Error)]
pub enum PlanError {
    #[error("不支持的查询: {0}")]
    Unsupported(String),
    #[error("无效的查询: {0}")]
    Invalid(String),
    #[error("优化错误: {0}")]
    Optimization(String),
}

impl Default for QueryPlanner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_select_plan() {
        let planner = QueryPlanner::new();

        let stmt = SqlStatement::Select(SelectStatement {
            distinct: false,
            columns: vec![SelectItem::Expr(Expr::Column { name: "id".to_string() })],
            from: TableReference::Table("users".to_string()),
            joins: vec![],
            where_clause: None,
            group_by: vec![],
            having: None,
            order_by: vec![],
            limit: None,
            offset: None,
        });

        let plan = planner.plan(&stmt).unwrap();

        // plan_select 总是会添加 Projection 层，所以顶层是 Projection，内部是 TableScan
        assert!(matches!(plan, PlanNode::Projection { .. }));
        if let PlanNode::Projection { input, .. } = plan {
            assert!(matches!(*input, PlanNode::TableScan { .. }));
        }
    }

    #[test]
    fn test_filter_plan() {
        let planner = QueryPlanner::new();

        let stmt = SqlStatement::Select(SelectStatement {
            distinct: false,
            columns: vec![SelectItem::Wildcard],
            from: TableReference::Table("users".to_string()),
            joins: vec![],
            where_clause: Some(Expr::BinaryOp {
                left: Box::new(Expr::Column { name: "age".to_string() }),
                op: BinaryOperator::GreaterThan,
                right: Box::new(Expr::Literal(Literal::Integer(18))),
            }),
            group_by: vec![],
            having: None,
            order_by: vec![],
            limit: None,
            offset: None,
        });

        let plan = planner.plan(&stmt).unwrap();

        // plan_select 在 Filter 上添加 Projection 层
        assert!(matches!(plan, PlanNode::Projection { .. }));
        if let PlanNode::Projection { input, .. } = plan {
            assert!(matches!(*input, PlanNode::Filter { .. }));
        }
    }
}
