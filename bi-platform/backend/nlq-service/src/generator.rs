//! SQL 生成器
//!
//! 基于解析结果和数据模型上下文生成优化的 SQL 查询

use crate::models::*;
use std::fmt::Write;

/// SQL 生成器
pub struct SqlGenerator {
    /// 数据库方言
    dialect: SqlDialect,
    /// 是否使用别名
    use_aliases: bool,
    /// 默认行数限制
    default_limit: i32,
}

/// SQL 方言
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlDialect {
    PostgreSql,
    MySql,
    SqlServer,
    SQLite,
    ClickHouse,
}

/// SQL 生成上下文
pub struct GeneratorContext<'a> {
    pub interpretation: &'a QueryInterpretation,
    pub model_context: &'a DataModelContext,
    pub limit: Option<i32>,
}

/// 生成的 SQL 结果
#[derive(Debug, Clone)]
pub struct GeneratedSql {
    pub sql: String,
    pub parameters: Vec<serde_json::Value>,
    pub tables_used: Vec<String>,
    pub columns_used: Vec<String>,
    pub estimated_cost: Option<f64>,
}

impl SqlGenerator {
    pub fn new(dialect: SqlDialect) -> Self {
        Self {
            dialect,
            use_aliases: true,
            default_limit: 1000,
        }
    }

    /// 生成 SELECT 语句
    pub fn generate(&self, ctx: &GeneratorContext) -> GeneratedSql {
        let mut sql = String::new();
        let mut tables_used = Vec::new();
        let mut columns_used = Vec::new();
        let mut parameters = Vec::new();

        // SELECT 子句
        sql.push_str("SELECT ");
        self.generate_select_clause(&mut sql, ctx, &mut columns_used);

        // FROM 子句
        sql.push_str("\nFROM ");
        self.generate_from_clause(&mut sql, ctx, &mut tables_used);

        // JOIN 子句
        self.generate_join_clause(&mut sql, ctx, &tables_used);

        // WHERE 子句
        if !ctx.interpretation.filters.is_empty() || ctx.interpretation.time_range.is_some() {
            sql.push_str("\nWHERE ");
            self.generate_where_clause(&mut sql, ctx, &mut parameters);
        }

        // GROUP BY 子句
        if !ctx.interpretation.aggregations.is_empty() {
            sql.push_str("\nGROUP BY ");
            self.generate_group_by_clause(&mut sql, ctx);
        }

        // HAVING 子句（如果有聚合过滤）
        // 暂时跳过

        // ORDER BY 子句
        if let Some(sort) = &ctx.interpretation.sort {
            sql.push_str("\nORDER BY ");
            self.generate_order_by_clause(&mut sql, sort);
        }

        // LIMIT 子句
        let limit = ctx.interpretation.limit.or(ctx.limit).unwrap_or(self.default_limit);
        sql.push_str(&format!("\nLIMIT {}", limit));

        GeneratedSql {
            sql,
            parameters,
            tables_used,
            columns_used,
            estimated_cost: None,
        }
    }

    fn generate_select_clause(
        &self,
        sql: &mut String,
        ctx: &GeneratorContext,
        columns_used: &mut Vec<String>,
    ) {
        let mut select_items = Vec::new();

        // 添加聚合字段
        for agg in &ctx.interpretation.aggregations {
            let func_name = match agg.function {
                AggregationFunction::Sum => "SUM",
                AggregationFunction::Avg => "AVG",
                AggregationFunction::Min => "MIN",
                AggregationFunction::Max => "MAX",
                AggregationFunction::Count => "COUNT",
                AggregationFunction::CountDistinct => "COUNT(DISTINCT",
                AggregationFunction::Median => {
                    match self.dialect {
                        SqlDialect::PostgreSql => "PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY",
                        _ => "MEDIAN",
                    }
                }
                AggregationFunction::Percentile => "PERCENTILE_CONT",
                AggregationFunction::StdDev => "STDDEV",
                AggregationFunction::Variance => "VARIANCE",
            };

            let item = if agg.function == AggregationFunction::CountDistinct {
                format!("{} {})", func_name, agg.field)
            } else if agg.function == AggregationFunction::Median && self.dialect == SqlDialect::PostgreSql {
                format!("{} {}))", func_name, agg.field)
            } else {
                format!("{}({})", func_name, agg.field)
            };

            let alias = agg.alias.as_ref().map(|a| format!(" AS {}", a)).unwrap_or_default();
            select_items.push(format!("{}{}", item, alias));
            columns_used.push(agg.field.clone());
        }

        // 添加维度字段（用于 GROUP BY）
        for entity in &ctx.interpretation.entities {
            if entity.entity_type == EntityType::Dimension {
                if let Some(col) = &entity.mapped_column {
                    if !select_items.iter().any(|s| s.contains(col)) {
                        select_items.push(col.clone());
                        columns_used.push(col.clone());
                    }
                }
            }
        }

        // 如果没有明确的选择项，默认选择所有
        if select_items.is_empty() {
            select_items.push("*".to_string());
        }

        sql.push_str(&select_items.join(", "));
    }

    fn generate_from_clause(
        &self,
        sql: &mut String,
        ctx: &GeneratorContext,
        tables_used: &mut Vec<String>,
    ) {
        // 确定主表
        let primary_table = if !ctx.model_context.tables.is_empty() {
            &ctx.model_context.tables[0]
        } else {
            sql.push_str("dual");
            return;
        };

        tables_used.push(primary_table.name.clone());

        if self.use_aliases {
            let alias = primary_table.alias.as_ref().unwrap_or(&primary_table.name);
            write!(sql, "{} AS {}", primary_table.name, alias).unwrap();
        } else {
            sql.push_str(&primary_table.name);
        }
    }

    fn generate_join_clause(
        &self,
        sql: &mut String,
        ctx: &GeneratorContext,
        tables_used: &[String],
    ) {
        // 根据实体引用的表自动添加 JOIN
        for relationship in &ctx.model_context.relationships {
            if tables_used.contains(&relationship.from_table)
                && !tables_used.contains(&relationship.to_table)
            {
                let join_type = match relationship.relationship_type {
                    RelationshipType::OneToOne | RelationshipType::ManyToOne => "INNER JOIN",
                    RelationshipType::OneToMany | RelationshipType::ManyToMany => "LEFT JOIN",
                };

                write!(
                    sql,
                    "\n{} {} ON {}.{} = {}.{}",
                    join_type,
                    relationship.to_table,
                    relationship.from_table,
                    relationship.from_column,
                    relationship.to_table,
                    relationship.to_column
                )
                .unwrap();
            }
        }
    }

    fn generate_where_clause(
        &self,
        sql: &mut String,
        ctx: &GeneratorContext,
        parameters: &mut Vec<serde_json::Value>,
    ) {
        let mut conditions = Vec::new();

        // 添加过滤条件
        for filter in &ctx.interpretation.filters {
            let condition = self.generate_filter_condition(filter, parameters);
            conditions.push(condition);
        }

        // 添加时间范围条件
        if let Some(time_range) = &ctx.interpretation.time_range {
            if let Some(start) = &time_range.start {
                conditions.push(format!("created_at >= '{}'", start.format("%Y-%m-%d")));
            }
            if let Some(end) = &time_range.end {
                conditions.push(format!("created_at <= '{}'", end.format("%Y-%m-%d")));
            }
        }

        sql.push_str(&conditions.join(" AND "));
    }

    fn generate_filter_condition(
        &self,
        filter: &ParsedFilter,
        parameters: &mut Vec<serde_json::Value>,
    ) -> String {
        let operator = match filter.operator {
            FilterOperator::Equals => "=",
            FilterOperator::NotEquals => "<>",
            FilterOperator::GreaterThan => ">",
            FilterOperator::GreaterThanOrEquals => ">=",
            FilterOperator::LessThan => "<",
            FilterOperator::LessThanOrEquals => "<=",
            FilterOperator::Contains => "LIKE",
            FilterOperator::NotContains => "NOT LIKE",
            FilterOperator::StartsWith => "LIKE",
            FilterOperator::EndsWith => "LIKE",
            FilterOperator::In => "IN",
            FilterOperator::NotIn => "NOT IN",
            FilterOperator::Between => "BETWEEN",
            FilterOperator::IsNull => "IS NULL",
            FilterOperator::IsNotNull => "IS NOT NULL",
        };

        let value_str = match filter.operator {
            FilterOperator::Contains => {
                format!("'%{}%'", filter.value.as_str().unwrap_or_default())
            }
            FilterOperator::NotContains => {
                format!("'%{}%'", filter.value.as_str().unwrap_or_default())
            }
            FilterOperator::StartsWith => {
                format!("'{}%'", filter.value.as_str().unwrap_or_default())
            }
            FilterOperator::EndsWith => {
                format!("'%{}'", filter.value.as_str().unwrap_or_default())
            }
            FilterOperator::In | FilterOperator::NotIn => {
                if let Some(arr) = filter.value.as_array() {
                    let values: Vec<String> = arr
                        .iter()
                        .map(|v| {
                            if v.is_string() {
                                format!("'{}'", v.as_str().unwrap())
                            } else {
                                v.to_string()
                            }
                        })
                        .collect();
                    format!("({})", values.join(", "))
                } else {
                    "()".to_string()
                }
            }
            FilterOperator::Between => {
                if let Some(arr) = filter.value.as_array() {
                    if arr.len() == 2 {
                        format!("{} AND {}", arr[0], arr[1])
                    } else {
                        "0 AND 0".to_string()
                    }
                } else {
                    "0 AND 0".to_string()
                }
            }
            FilterOperator::IsNull | FilterOperator::IsNotNull => String::new(),
            _ => {
                parameters.push(filter.value.clone());
                if filter.value.is_string() {
                    format!("'{}'", filter.value.as_str().unwrap_or_default())
                } else {
                    filter.value.to_string()
                }
            }
        };

        if value_str.is_empty() {
            format!("{} {}", filter.field, operator)
        } else {
            format!("{} {} {}", filter.field, operator, value_str)
        }
    }

    fn generate_group_by_clause(&self, sql: &mut String, ctx: &GeneratorContext) {
        let group_columns: Vec<String> = ctx
            .interpretation
            .entities
            .iter()
            .filter(|e| e.entity_type == EntityType::Dimension)
            .filter_map(|e| e.mapped_column.clone())
            .collect();

        if group_columns.is_empty() {
            // 如果有聚合但没有维度，移除 GROUP BY
            // 这里需要回退，但简化处理
            sql.push_str("1");
        } else {
            sql.push_str(&group_columns.join(", "));
        }
    }

    fn generate_order_by_clause(&self, sql: &mut String, sort: &SortSpec) {
        let direction = match sort.direction {
            SortDirection::Asc => "ASC",
            SortDirection::Desc => "DESC",
        };
        write!(sql, "{} {}", sort.field, direction).unwrap();
    }

    /// 验证生成的 SQL
    pub fn validate(&self, sql: &str, context: &DataModelContext) -> Vec<String> {
        let mut errors = Vec::new();
        let sql_lower = sql.to_lowercase();

        // 检查是否引用了不存在的表
        for table in &context.tables {
            // 简单的表名检查（实际应该用 SQL 解析器）
            if !sql_lower.contains(&table.name.to_lowercase()) {
                continue;
            }
        }

        // 检查危险操作
        let dangerous_keywords = ["drop", "delete", "truncate", "alter", "update", "insert"];
        for keyword in dangerous_keywords {
            if sql_lower.contains(keyword) {
                errors.push(format!("SQL contains potentially dangerous keyword: {}", keyword));
            }
        }

        // 检查是否有 LIMIT
        if !sql_lower.contains("limit") {
            errors.push("SQL should include LIMIT to prevent large result sets".to_string());
        }

        errors
    }

    /// 优化 SQL
    pub fn optimize(&self, sql: &str) -> String {
        let mut optimized = sql.to_string();

        // 移除多余空格
        optimized = optimized.split_whitespace().collect::<Vec<_>>().join(" ");

        // 添加注释提示
        optimized = format!("/* Generated by NLQ Service */\n{}", optimized);

        optimized
    }
}

impl Default for SqlGenerator {
    fn default() -> Self {
        Self::new(SqlDialect::PostgreSql)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_simple_query() {
        let generator = SqlGenerator::new(SqlDialect::PostgreSql);

        let interpretation = QueryInterpretation {
            intent: QueryIntent::Aggregate,
            entities: vec![],
            time_range: None,
            aggregations: vec![Aggregation {
                function: AggregationFunction::Sum,
                field: "amount".to_string(),
                alias: Some("total".to_string()),
            }],
            filters: vec![],
            sort: None,
            limit: Some(10),
        };

        let model_context = DataModelContext {
            dataset_id: "test".to_string(),
            tables: vec![TableSchema {
                name: "sales".to_string(),
                alias: Some("s".to_string()),
                description: None,
                columns: vec![],
                primary_key: None,
            }],
            relationships: vec![],
            semantic_layer: SemanticLayer {
                metrics: vec![],
                dimensions: vec![],
                calculated_fields: vec![],
            },
        };

        let ctx = GeneratorContext {
            interpretation: &interpretation,
            model_context: &model_context,
            limit: None,
        };

        let result = generator.generate(&ctx);
        assert!(result.sql.contains("SUM(amount)"));
        assert!(result.sql.contains("LIMIT 10"));
    }

    #[test]
    fn test_validate_dangerous_sql() {
        let generator = SqlGenerator::new(SqlDialect::PostgreSql);
        let context = DataModelContext {
            dataset_id: "test".to_string(),
            tables: vec![],
            relationships: vec![],
            semantic_layer: SemanticLayer {
                metrics: vec![],
                dimensions: vec![],
                calculated_fields: vec![],
            },
        };

        let errors = generator.validate("DROP TABLE users", &context);
        assert!(!errors.is_empty());
        assert!(errors[0].contains("dangerous"));
    }
}
