//! SQL 生成器
//!
//! 将查询计划转换为目标数据源的 SQL

use std::fmt::Write;

/// SQL 方言
#[derive(Debug, Clone, Copy)]
pub enum SqlDialect {
    PostgreSQL,
    MySQL,
    SQLServer,
    BigQuery,
    Snowflake,
    ClickHouse,
}

/// SQL 生成器
pub struct SqlGenerator {
    dialect: SqlDialect,
}

impl SqlGenerator {
    /// 创建 SQL 生成器
    pub fn new(dialect: SqlDialect) -> Self {
        Self { dialect }
    }

    /// 生成 SELECT 语句
    pub fn generate_select(
        &self,
        table: &str,
        fields: &[FieldSpec],
        filters: &[FilterSpec],
        group_by: &[String],
        order_by: &[OrderSpec],
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> String {
        let mut sql = String::new();

        // SELECT
        sql.push_str("SELECT ");
        let field_list: Vec<String> = fields
            .iter()
            .map(|f| self.format_field(f))
            .collect();
        sql.push_str(&field_list.join(", "));

        // FROM
        sql.push_str("\nFROM ");
        sql.push_str(&self.quote_identifier(table));

        // WHERE
        if !filters.is_empty() {
            sql.push_str("\nWHERE ");
            let conditions: Vec<String> = filters
                .iter()
                .map(|f| self.format_filter(f))
                .collect();
            sql.push_str(&conditions.join(" AND "));
        }

        // GROUP BY
        if !group_by.is_empty() {
            sql.push_str("\nGROUP BY ");
            let groups: Vec<String> = group_by
                .iter()
                .map(|g| self.quote_identifier(g))
                .collect();
            sql.push_str(&groups.join(", "));
        }

        // ORDER BY
        if !order_by.is_empty() {
            sql.push_str("\nORDER BY ");
            let orders: Vec<String> = order_by
                .iter()
                .map(|o| self.format_order(o))
                .collect();
            sql.push_str(&orders.join(", "));
        }

        // LIMIT / OFFSET
        self.append_pagination(&mut sql, limit, offset);

        sql
    }

    /// 格式化字段
    fn format_field(&self, field: &FieldSpec) -> String {
        let mut result = String::new();

        if let Some(agg) = &field.aggregation {
            write!(result, "{}({})", agg.to_uppercase(), self.quote_identifier(&field.name)).unwrap();
        } else {
            result.push_str(&self.quote_identifier(&field.name));
        }

        if let Some(alias) = &field.alias {
            write!(result, " AS {}", self.quote_identifier(alias)).unwrap();
        }

        result
    }

    /// 格式化过滤条件
    fn format_filter(&self, filter: &FilterSpec) -> String {
        let field = self.quote_identifier(&filter.field);
        let value = self.format_value(&filter.value);

        match filter.operator.as_str() {
            "eq" => format!("{} = {}", field, value),
            "ne" => format!("{} <> {}", field, value),
            "lt" => format!("{} < {}", field, value),
            "le" => format!("{} <= {}", field, value),
            "gt" => format!("{} > {}", field, value),
            "ge" => format!("{} >= {}", field, value),
            "in" => {
                let values = self.format_in_values(&filter.value);
                format!("{} IN ({})", field, values)
            }
            "not_in" => {
                let values = self.format_in_values(&filter.value);
                format!("{} NOT IN ({})", field, values)
            }
            "like" => format!("{} LIKE {}", field, value),
            "not_like" => format!("{} NOT LIKE {}", field, value),
            "is_null" => format!("{} IS NULL", field),
            "is_not_null" => format!("{} IS NOT NULL", field),
            "between" => {
                if let serde_json::Value::Array(arr) = &filter.value {
                    if arr.len() == 2 {
                        let low = self.format_value(&arr[0]);
                        let high = self.format_value(&arr[1]);
                        return format!("{} BETWEEN {} AND {}", field, low, high);
                    }
                }
                format!("{} = {}", field, value)
            }
            _ => format!("{} = {}", field, value),
        }
    }

    /// 格式化排序
    fn format_order(&self, order: &OrderSpec) -> String {
        let field = self.quote_identifier(&order.field);
        let direction = if order.descending { "DESC" } else { "ASC" };
        format!("{} {}", field, direction)
    }

    /// 格式化值
    fn format_value(&self, value: &serde_json::Value) -> String {
        match value {
            serde_json::Value::Null => "NULL".to_string(),
            serde_json::Value::Bool(b) => {
                match self.dialect {
                    SqlDialect::PostgreSQL => b.to_string(),
                    SqlDialect::MySQL => if *b { "1" } else { "0" }.to_string(),
                    _ => b.to_string(),
                }
            }
            serde_json::Value::Number(n) => n.to_string(),
            serde_json::Value::String(s) => self.escape_string(s),
            serde_json::Value::Array(_) => self.format_in_values(value),
            serde_json::Value::Object(_) => "NULL".to_string(),
        }
    }

    /// 格式化 IN 值列表
    fn format_in_values(&self, value: &serde_json::Value) -> String {
        if let serde_json::Value::Array(arr) = value {
            arr.iter()
                .map(|v| self.format_value(v))
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            self.format_value(value)
        }
    }

    /// 转义字符串
    fn escape_string(&self, s: &str) -> String {
        let escaped = s.replace('\'', "''");
        format!("'{}'", escaped)
    }

    /// 引用标识符
    fn quote_identifier(&self, name: &str) -> String {
        match self.dialect {
            SqlDialect::PostgreSQL | SqlDialect::Snowflake => format!("\"{}\"", name),
            SqlDialect::MySQL => format!("`{}`", name),
            SqlDialect::SQLServer => format!("[{}]", name),
            SqlDialect::BigQuery => format!("`{}`", name),
            SqlDialect::ClickHouse => format!("\"{}\"", name),
        }
    }

    /// 添加分页
    fn append_pagination(&self, sql: &mut String, limit: Option<u32>, offset: Option<u32>) {
        match self.dialect {
            SqlDialect::PostgreSQL | SqlDialect::MySQL | SqlDialect::Snowflake | SqlDialect::ClickHouse => {
                if let Some(l) = limit {
                    write!(sql, "\nLIMIT {}", l).unwrap();
                }
                if let Some(o) = offset {
                    if offset.is_some() && limit.is_none() {
                        // PostgreSQL 需要 LIMIT 才能用 OFFSET
                        sql.push_str("\nLIMIT ALL");
                    }
                    write!(sql, " OFFSET {}", o).unwrap();
                }
            }
            SqlDialect::SQLServer => {
                if limit.is_some() || offset.is_some() {
                    let o = offset.unwrap_or(0);
                    let l = limit.unwrap_or(u32::MAX);
                    write!(sql, "\nOFFSET {} ROWS FETCH NEXT {} ROWS ONLY", o, l).unwrap();
                }
            }
            SqlDialect::BigQuery => {
                if let Some(l) = limit {
                    write!(sql, "\nLIMIT {}", l).unwrap();
                }
                if let Some(o) = offset {
                    write!(sql, " OFFSET {}", o).unwrap();
                }
            }
        }
    }
}

/// 字段规范
#[derive(Debug)]
pub struct FieldSpec {
    pub name: String,
    pub aggregation: Option<String>,
    pub alias: Option<String>,
}

/// 过滤规范
#[derive(Debug)]
pub struct FilterSpec {
    pub field: String,
    pub operator: String,
    pub value: serde_json::Value,
}

/// 排序规范
#[derive(Debug)]
pub struct OrderSpec {
    pub field: String,
    pub descending: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_select() {
        let generator = SqlGenerator::new(SqlDialect::PostgreSQL);

        let sql = generator.generate_select(
            "orders",
            &[
                FieldSpec {
                    name: "customer_id".to_string(),
                    aggregation: None,
                    alias: None,
                },
                FieldSpec {
                    name: "total".to_string(),
                    aggregation: Some("SUM".to_string()),
                    alias: Some("total_amount".to_string()),
                },
            ],
            &[
                FilterSpec {
                    field: "status".to_string(),
                    operator: "eq".to_string(),
                    value: serde_json::json!("completed"),
                },
            ],
            &["customer_id".to_string()],
            &[
                OrderSpec {
                    field: "total_amount".to_string(),
                    descending: true,
                },
            ],
            Some(10),
            Some(0),
        );

        assert!(sql.contains("SELECT"));
        assert!(sql.contains("SUM(\"total\") AS \"total_amount\""));
        assert!(sql.contains("WHERE"));
        assert!(sql.contains("GROUP BY"));
        assert!(sql.contains("ORDER BY"));
        assert!(sql.contains("LIMIT 10"));
    }
}
