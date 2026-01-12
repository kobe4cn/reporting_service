//! 优化规则实现

use super::OptimizationRule;
use crate::services::query_service::{QueryPlan, PlanOperation};

/// 谓词下推
/// 将过滤条件尽可能下推到数据源
pub struct PredicatePushdown;

impl PredicatePushdown {
    pub fn new() -> Self {
        Self
    }
}

impl OptimizationRule for PredicatePushdown {
    fn name(&self) -> &str {
        "PredicatePushdown"
    }

    fn apply(&self, mut plan: QueryPlan) -> QueryPlan {
        // 递归处理子节点
        plan.children = plan
            .children
            .into_iter()
            .map(|child| self.apply(child))
            .collect();

        // 如果当前是 Filter，尝试将其下推
        if let PlanOperation::Filter { conditions } = &plan.operation {
            if let Some(child) = plan.children.first() {
                // 可以下推到 TableScan 或 Join
                match &child.operation {
                    PlanOperation::TableScan { .. } => {
                        // 将过滤合并到扫描中
                        // 实际实现中会修改 TableScan 以包含过滤条件
                    }
                    PlanOperation::Join { .. } => {
                        // 尝试将条件下推到 Join 的适当一侧
                    }
                    _ => {}
                }
            }
        }

        plan
    }

    fn is_applicable(&self, plan: &QueryPlan) -> bool {
        matches!(plan.operation, PlanOperation::Filter { .. })
    }
}

/// 投影裁剪
/// 移除不需要的列，减少数据传输
pub struct ProjectionPruning;

impl ProjectionPruning {
    pub fn new() -> Self {
        Self
    }

    /// 收集查询计划需要的所有字段
    fn collect_required_fields(&self, plan: &QueryPlan) -> Vec<String> {
        let mut fields = Vec::new();

        match &plan.operation {
            PlanOperation::Projection { fields: proj_fields } => {
                fields.extend(proj_fields.clone());
            }
            PlanOperation::Filter { conditions } => {
                // 从条件中提取字段名
                for cond in conditions {
                    // 简化：假设条件格式为 "field op value"
                    if let Some(field) = cond.split_whitespace().next() {
                        fields.push(field.to_string());
                    }
                }
            }
            PlanOperation::Sort { specs } => {
                for spec in specs {
                    if let Some(field) = spec.split_whitespace().next() {
                        fields.push(field.to_string());
                    }
                }
            }
            PlanOperation::Aggregation { group_by, aggregates } => {
                fields.extend(group_by.clone());
                // 从聚合中提取字段
                for agg in aggregates {
                    if let Some(start) = agg.find('(') {
                        if let Some(end) = agg.find(')') {
                            let field = &agg[start + 1..end];
                            fields.push(field.to_string());
                        }
                    }
                }
            }
            _ => {}
        }

        // 递归收集子节点需要的字段
        for child in &plan.children {
            fields.extend(self.collect_required_fields(child));
        }

        fields
    }
}

impl OptimizationRule for ProjectionPruning {
    fn name(&self) -> &str {
        "ProjectionPruning"
    }

    fn apply(&self, mut plan: QueryPlan) -> QueryPlan {
        // 递归处理子节点
        plan.children = plan
            .children
            .into_iter()
            .map(|child| self.apply(child))
            .collect();

        // 如果是 TableScan，限制只扫描需要的列
        if let PlanOperation::TableScan { table } = &plan.operation {
            let required_fields = self.collect_required_fields(&plan);
            // 实际实现中会修改 TableScan 以只选择需要的列
        }

        plan
    }

    fn is_applicable(&self, plan: &QueryPlan) -> bool {
        matches!(plan.operation, PlanOperation::TableScan { .. })
    }
}

/// 常量折叠
/// 在编译时计算常量表达式
pub struct ConstantFolding;

impl ConstantFolding {
    pub fn new() -> Self {
        Self
    }

    /// 尝试计算常量表达式
    fn evaluate_constant(&self, expr: &str) -> Option<String> {
        // 简化实现：只处理简单的数学运算
        // 实际实现会有完整的表达式解析和求值

        // 例如: "1 + 1" -> "2"
        let parts: Vec<&str> = expr.split_whitespace().collect();
        if parts.len() == 3 {
            let left: f64 = parts[0].parse().ok()?;
            let right: f64 = parts[2].parse().ok()?;
            let result = match parts[1] {
                "+" => left + right,
                "-" => left - right,
                "*" => left * right,
                "/" if right != 0.0 => left / right,
                _ => return None,
            };
            return Some(result.to_string());
        }

        None
    }
}

impl OptimizationRule for ConstantFolding {
    fn name(&self) -> &str {
        "ConstantFolding"
    }

    fn apply(&self, mut plan: QueryPlan) -> QueryPlan {
        // 递归处理子节点
        plan.children = plan
            .children
            .into_iter()
            .map(|child| self.apply(child))
            .collect();

        // 处理 Filter 中的常量条件
        if let PlanOperation::Filter { conditions } = &mut plan.operation {
            for condition in conditions.iter_mut() {
                if let Some(evaluated) = self.evaluate_constant(condition) {
                    *condition = evaluated;
                }
            }

            // 移除恒真条件 (如 "1 = 1")
            conditions.retain(|c| c != "true" && c != "1");

            // 如果有恒假条件，整个过滤结果为空
            // 实际实现中会返回一个空结果计划
        }

        plan
    }

    fn is_applicable(&self, plan: &QueryPlan) -> bool {
        matches!(plan.operation, PlanOperation::Filter { .. })
    }
}

/// Join 重排序
/// 根据表大小和选择性重新排列 Join 顺序
pub struct JoinReordering;

impl JoinReordering {
    pub fn new() -> Self {
        Self
    }
}

impl OptimizationRule for JoinReordering {
    fn name(&self) -> &str {
        "JoinReordering"
    }

    fn apply(&self, mut plan: QueryPlan) -> QueryPlan {
        // 递归处理子节点
        plan.children = plan
            .children
            .into_iter()
            .map(|child| self.apply(child))
            .collect();

        // TODO: 实现 Join 重排序逻辑
        // 1. 收集所有参与 Join 的表
        // 2. 估算每个表的大小
        // 3. 使用动态规划或贪心算法找到最优 Join 顺序

        plan
    }

    fn is_applicable(&self, plan: &QueryPlan) -> bool {
        matches!(plan.operation, PlanOperation::Join { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constant_folding() {
        let rule = ConstantFolding::new();

        assert_eq!(rule.evaluate_constant("1 + 1"), Some("2".to_string()));
        assert_eq!(rule.evaluate_constant("10 * 5"), Some("50".to_string()));
        assert_eq!(rule.evaluate_constant("invalid"), None);
    }
}
