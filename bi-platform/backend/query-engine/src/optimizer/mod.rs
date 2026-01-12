//! 查询优化器

pub mod rules;

use crate::services::query_service::{QueryPlan, PlanOperation};

/// 优化规则 trait
pub trait OptimizationRule: Send + Sync {
    /// 规则名称
    fn name(&self) -> &str;

    /// 应用优化规则
    fn apply(&self, plan: QueryPlan) -> QueryPlan;

    /// 是否适用于当前计划
    fn is_applicable(&self, plan: &QueryPlan) -> bool;
}

/// 查询优化器
pub struct QueryOptimizer {
    rules: Vec<Box<dyn OptimizationRule>>,
}

impl QueryOptimizer {
    /// 创建查询优化器
    pub fn new() -> Self {
        Self {
            rules: vec![
                Box::new(rules::PredicatePushdown::new()),
                Box::new(rules::ProjectionPruning::new()),
                Box::new(rules::ConstantFolding::new()),
            ],
        }
    }

    /// 优化查询计划
    pub fn optimize(&self, mut plan: QueryPlan) -> QueryPlan {
        // 迭代应用优化规则直到计划不再变化
        let max_iterations = 10;

        for _ in 0..max_iterations {
            let mut changed = false;

            for rule in &self.rules {
                if rule.is_applicable(&plan) {
                    let new_plan = rule.apply(plan);
                    // 简化的变化检测
                    plan = new_plan;
                    changed = true;
                }
            }

            if !changed {
                break;
            }
        }

        plan
    }

    /// 估算查询成本
    pub fn estimate_cost(&self, plan: &QueryPlan) -> f64 {
        let child_cost: f64 = plan.children.iter().map(|c| self.estimate_cost(c)).sum();
        plan.cost + child_cost
    }

    /// 估算结果行数
    pub fn estimate_rows(&self, plan: &QueryPlan) -> u64 {
        match &plan.operation {
            PlanOperation::TableScan { .. } => 10000, // 默认估算
            PlanOperation::Filter { .. } => {
                // 假设过滤减少 50% 的行
                let input_rows = plan
                    .children
                    .first()
                    .map(|c| self.estimate_rows(c))
                    .unwrap_or(10000);
                input_rows / 2
            }
            PlanOperation::Aggregation { group_by, .. } => {
                // 聚合后的行数取决于 group by 的基数
                let input_rows = plan
                    .children
                    .first()
                    .map(|c| self.estimate_rows(c))
                    .unwrap_or(10000);

                // 简化估算：假设每个 group by 字段减少 10 倍
                let reduction = 10u64.pow(group_by.len() as u32);
                (input_rows / reduction).max(1)
            }
            PlanOperation::Limit { count, .. } => {
                let input_rows = plan
                    .children
                    .first()
                    .map(|c| self.estimate_rows(c))
                    .unwrap_or(10000);
                input_rows.min(*count)
            }
            _ => {
                plan.children
                    .first()
                    .map(|c| self.estimate_rows(c))
                    .unwrap_or(10000)
            }
        }
    }
}

impl Default for QueryOptimizer {
    fn default() -> Self {
        Self::new()
    }
}
