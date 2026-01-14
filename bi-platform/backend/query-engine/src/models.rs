//! 查询引擎核心模型
//!
//! 定义 SQL 抽象语法树 (AST) 节点和相关的数据结构。

use serde::{Deserialize, Serialize};

/// SQL 语句类型
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SqlStatement {
    Select(SelectStatement),
    Insert(InsertStatement),
    Update(UpdateStatement),
    Delete(DeleteStatement),
}

/// SELECT 语句
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SelectStatement {
    pub distinct: bool,
    pub columns: Vec<SelectItem>,
    pub from: TableReference,
    pub joins: Vec<Join>,
    pub where_clause: Option<Expr>,
    pub group_by: Vec<Expr>,
    pub having: Option<Expr>,
    pub order_by: Vec<OrderBy>,
    pub limit: Option<u64>,
    pub offset: Option<u64>,
}

/// SELECT 列项
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SelectItem {
    /// 通配符 (*)
    Wildcard,
    /// 表名.通配符 (table.*)
    QualifiedWildcard(String),
    /// 表达式
    Expr(Expr),
    /// 表达式带别名
    ExprWithAlias { expr: Expr, alias: String },
}

/// 表引用
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TableReference {
    /// 直接表名
    Table(String),
    /// 表名带别名
    TableWithAlias { name: String, alias: String },
    /// 子查询
    Subquery { query: Box<SelectStatement>, alias: String },
    /// JOIN 子表达式 (用于复杂 FROM)
    Join(Box<Join>),
}

/// JOIN
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Join {
    pub join_type: JoinType,
    pub table: TableReference,
    pub on: Option<Expr>,
    pub using: Vec<String>,
}

/// JOIN 类型
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum JoinType {
    Inner,
    Left,
    Right,
    Full,
    Cross,
    LeftSemi,
    LeftAnti,
}

/// 表达式
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    /// 通配符 (*)
    Wildcard,
    /// 字面值
    Literal(Literal),
    /// 列引用
    Column { name: String },
    /// 限定列引用 (table.column)
    QualifiedColumn { table: String, name: String },
    /// 函数调用
    Function { name: String, args: Vec<Expr> },
    /// 聚合函数
    Aggregate { name: String, args: Vec<Expr>, distinct: bool },
    /// 二元操作
    BinaryOp {
        left: Box<Expr>,
        op: BinaryOperator,
        right: Box<Expr>,
    },
    /// 一元操作
    UnaryOp { op: UnaryOperator, expr: Box<Expr> },
    /// CASE WHEN 表达式
    Case {
        cases: Vec<(Expr, Expr)>,
        else_expr: Option<Box<Expr>>,
    },
    /// 子查询
    Subquery(Box<SelectStatement>),
    /// CAST 表达式
    Cast { expr: Box<Expr>, data_type: String },
    /// EXISTS 子查询
    Exists(Box<SelectStatement>),
    /// IN 子查询或列表
    In {
        expr: Box<Expr>,
        list: Option<Vec<Expr>>,
        subquery: Option<Box<SelectStatement>>,
        negated: bool,
    },
    /// BETWEEN 表达式
    Between {
        expr: Box<Expr>,
        low: Box<Expr>,
        high: Box<Expr>,
        negated: bool,
    },
    /// IS NULL / IS NOT NULL
    IsNull { expr: Box<Expr>, negated: bool },
    /// LIKE 表达式
    Like {
        expr: Box<Expr>,
        pattern: Box<Expr>,
        negated: bool,
    },
    /// 括号
    Parenthesized(Box<Expr>),
}

/// 字面值
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Literal {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Date(String),
    Time(String),
    DateTime(String),
}

/// 二元操作符
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum BinaryOperator {
    /// 算术运算
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    /// 比较运算
    Equal,
    NotEqual,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    /// 逻辑运算
    And,
    Or,
    /// 字符串运算
    Concat,
    Like,
    ILike,
    In,
    NotIn,
}

/// 一元操作符
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum UnaryOperator {
    Positive,
    Negative,
    Not,
    IsNull,
    IsNotNull,
}

/// ORDER BY 子句
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderBy {
    pub expr: Expr,
    pub direction: SortDirection,
    pub nulls_first: bool,
}

/// 排序方向
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SortDirection {
    Asc,
    Desc,
}

/// INSERT 语句
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsertStatement {
    pub table: String,
    pub columns: Vec<String>,
    pub values: Vec<Vec<Expr>>,
    pub select: Option<SelectStatement>,
}

/// UPDATE 语句
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdateStatement {
    pub table: String,
    pub assignments: Vec<(String, Expr)>,
    pub where_clause: Option<Expr>,
}

/// DELETE 语句
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeleteStatement {
    pub table: String,
    pub where_clause: Option<Expr>,
}

/// 数据源类型
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum DataSourceType {
    PostgreSQL,
    MySQL,
    SQLServer,
    Oracle,
    BigQuery,
    Snowflake,
    ClickHouse,
    DuckDB,
}

impl DataSourceType {
    /// 获取方言名称
    pub fn dialect_name(&self) -> &str {
        match self {
            DataSourceType::PostgreSQL => "postgresql",
            DataSourceType::MySQL => "mysql",
            DataSourceType::SQLServer => "sqlserver",
            DataSourceType::Oracle => "oracle",
            DataSourceType::BigQuery => "bigquery",
            DataSourceType::Snowflake => "snowflake",
            DataSourceType::ClickHouse => "clickhouse",
            DataSourceType::DuckDB => "duckdb",
        }
    }

    /// 是否支持 LIMIT/OFFSET
    pub fn supports_limit_offset(&self) -> bool {
        !matches!(self, DataSourceType::SQLServer | DataSourceType::Oracle)
    }

    /// 是否支持 CTE (WITH 子句)
    pub fn supports_cte(&self) -> bool {
        !matches!(self, DataSourceType::MySQL)
    }
}

/// SQL 生成器
pub struct SqlGenerator {
    dialect: DataSourceType,
    pretty_print: bool,
}

impl SqlGenerator {
    /// 创建 SQL 生成器
    pub fn new(dialect: DataSourceType) -> Self {
        Self {
            dialect,
            pretty_print: false,
        }
    }

    /// 创建格式化的 SQL 生成器
    pub fn with_pretty_print(dialect: DataSourceType) -> Self {
        Self {
            dialect,
            pretty_print: true,
        }
    }

    /// 生成 SQL
    pub fn generate(&self, stmt: &SqlStatement) -> String {
        match stmt {
            SqlStatement::Select(s) => self.generate_select(s),
            SqlStatement::Insert(s) => self.generate_insert(s),
            SqlStatement::Update(s) => self.generate_update(s),
            SqlStatement::Delete(s) => self.generate_delete(s),
        }
    }

    /// 生成 SELECT 语句
    fn generate_select(&self, stmt: &SelectStatement) -> String {
        let indent = if self.pretty_print { "\n  " } else { " " };
        let newline = if self.pretty_print { "\n" } else { " " };

        let mut sql = String::from("SELECT");

        if stmt.distinct {
            sql.push_str(" DISTINCT");
        }

        sql.push_str(indent);
        sql.push_str(
            &stmt
                .columns
                .iter()
                .map(|c| self.generate_select_item(c))
                .collect::<Vec<_>>()
                .join(", "),
        );

        sql.push_str(newline);
        sql.push_str("FROM ");
        sql.push_str(&self.generate_table_reference(&stmt.from));

        for join in &stmt.joins {
            sql.push_str(newline);
            sql.push_str(&self.generate_join(join));
        }

        if let Some(where_clause) = &stmt.where_clause {
            sql.push_str(newline);
            sql.push_str("WHERE ");
            sql.push_str(&self.generate_expr(where_clause));
        }

        if !stmt.group_by.is_empty() {
            sql.push_str(newline);
            sql.push_str("GROUP BY ");
            sql.push_str(
                &stmt
                    .group_by
                    .iter()
                    .map(|e| self.generate_expr(e))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }

        if let Some(having) = &stmt.having {
            sql.push_str(newline);
            sql.push_str("HAVING ");
            sql.push_str(&self.generate_expr(having));
        }

        if !stmt.order_by.is_empty() {
            sql.push_str(newline);
            sql.push_str("ORDER BY ");
            sql.push_str(
                &stmt
                    .order_by
                    .iter()
                    .map(|o| self.generate_order_by(o))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }

        if self.dialect.supports_limit_offset() {
            if let Some(limit) = stmt.limit {
                sql.push_str(newline);
                sql.push_str(&format!("LIMIT {}", limit));
            }
            if let Some(offset) = stmt.offset {
                sql.push_str(newline);
                sql.push_str(&format!("OFFSET {}", offset));
            }
        } else if self.dialect == DataSourceType::SQLServer {
            if let Some(limit) = stmt.limit {
                let offset = stmt.offset.unwrap_or(0);
                if offset == 0 {
                    sql = sql.replacen("SELECT", &format!("SELECT TOP {}", limit), 1);
                } else {
                    sql.push_str(newline);
                    sql.push_str(&format!("OFFSET {} ROWS FETCH NEXT {} ROWS ONLY", offset, limit));
                }
            }
        }

        sql
    }

    /// 生成 SELECT 列项
    fn generate_select_item(&self, item: &SelectItem) -> String {
        match item {
            SelectItem::Wildcard => "*".to_string(),
            SelectItem::QualifiedWildcard(table) => format!("{}.*", table),
            SelectItem::Expr(expr) => self.generate_expr(expr),
            SelectItem::ExprWithAlias { expr, alias } => {
                format!("{} AS {}", self.generate_expr(expr), alias)
            }
        }
    }

    /// 生成表引用
    fn generate_table_reference(&self, table: &TableReference) -> String {
        match table {
            TableReference::Table(name) => name.clone(),
            TableReference::TableWithAlias { name, alias } => format!("{} AS {}", name, alias),
            TableReference::Subquery { query, alias } => {
                format!("({}) AS {}", self.generate_select(query), alias)
            }
            TableReference::Join(join) => self.generate_join(join),
        }
    }

    /// 生成 JOIN
    fn generate_join(&self, join: &Join) -> String {
        let join_type = match join.join_type {
            JoinType::Inner => "INNER JOIN",
            JoinType::Left => "LEFT JOIN",
            JoinType::Right => "RIGHT JOIN",
            JoinType::Full => "FULL JOIN",
            JoinType::Cross => "CROSS JOIN",
            JoinType::LeftSemi => "LEFT SEMI JOIN",
            JoinType::LeftAnti => "LEFT ANTI JOIN",
        };

        let table = self.generate_table_reference(&join.table);

        if !join.using.is_empty() {
            format!(
                "{} {} USING ({})",
                join_type,
                table,
                join.using.join(", ")
            )
        } else if let Some(on) = &join.on {
            format!("{} {} ON {}", join_type, table, self.generate_expr(on))
        } else {
            format!("{} {}", join_type, table)
        }
    }

    /// 生成表达式
    fn generate_expr(&self, expr: &Expr) -> String {
        match expr {
            Expr::Wildcard => "*".to_string(),
            Expr::Literal(lit) => self.generate_literal(lit),
            Expr::Column { name } => name.clone(),
            Expr::QualifiedColumn { table, name } => format!("{}.{}", table, name),
            Expr::Function { name, args } => {
                let args_str = args.iter().map(|a| self.generate_expr(a)).collect::<Vec<_>>().join(", ");
                format!("{}({})", name, args_str)
            }
            Expr::Aggregate { name, args, distinct } => {
                let distinct_str = if *distinct { "DISTINCT " } else { "" };
                let args_str = args.iter().map(|a| self.generate_expr(a)).collect::<Vec<_>>().join(", ");
                format!("{}({}{})", name, distinct_str, args_str)
            }
            Expr::BinaryOp { left, op, right } => {
                format!("({} {} {})", self.generate_expr(left), self.generate_binary_op(op), self.generate_expr(right))
            }
            Expr::UnaryOp { op, expr } => {
                format!("{}{}", self.generate_unary_op(op), self.generate_expr(expr))
            }
            Expr::Case { cases, else_expr } => {
                let cases_str = cases
                    .iter()
                    .map(|(cond, result)| {
                        format!("WHEN {} THEN {}", self.generate_expr(cond), self.generate_expr(result))
                    })
                    .collect::<Vec<_>>()
                    .join(" ");

                let else_str = else_expr
                    .as_ref()
                    .map(|e| format!(" ELSE {}", self.generate_expr(e)))
                    .unwrap_or_default();

                format!("CASE {} {} END", cases_str, else_str)
            }
            Expr::Subquery(query) => format!("({})", self.generate_select(query)),
            Expr::Cast { expr, data_type } => {
                format!("CAST({} AS {})", self.generate_expr(expr), data_type)
            }
            Expr::Exists(query) => format!("EXISTS ({})", self.generate_select(query)),
            Expr::In { expr, list, subquery, negated } => {
                let not = if *negated { "NOT " } else { "" };
                let list_str = list.as_ref().map(|l| {
                    l.iter().map(|e| self.generate_expr(e)).collect::<Vec<_>>().join(", ")
                }).unwrap_or_default();

                if let Some(sq) = subquery {
                    format!("{}{} IN ({})", not, self.generate_expr(expr), self.generate_select(sq))
                } else {
                    format!("{}{} IN ({})", not, self.generate_expr(expr), list_str)
                }
            }
            Expr::Between { expr, low, high, negated } => {
                let not = if *negated { "NOT " } else { "" };
                format!(
                    "{}{} BETWEEN {} AND {}",
                    self.generate_expr(expr),
                    not,
                    self.generate_expr(low),
                    self.generate_expr(high)
                )
            }
            Expr::IsNull { expr, negated } => {
                if *negated {
                    format!("{} IS NOT NULL", self.generate_expr(expr))
                } else {
                    format!("{} IS NULL", self.generate_expr(expr))
                }
            }
            Expr::Like { expr, pattern, negated } => {
                let not = if *negated { "NOT " } else { "" };
                format!("{}{} LIKE {}", self.generate_expr(expr), not, self.generate_expr(pattern))
            }
            Expr::Parenthesized(e) => format!("({})", self.generate_expr(e)),
        }
    }

    /// 生成字面值
    fn generate_literal(&self, lit: &Literal) -> String {
        match lit {
            Literal::Null => "NULL".to_string(),
            Literal::Boolean(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
            Literal::Integer(i) => i.to_string(),
            Literal::Float(f) => f.to_string(),
            Literal::String(s) => format!("'{}'", s.replace('\'', "''")),
            Literal::Date(d) => format!("DATE '{}'", d),
            Literal::Time(t) => format!("TIME '{}'", t),
            Literal::DateTime(dt) => match self.dialect {
                DataSourceType::PostgreSQL => format!("TIMESTAMP '{}'", dt),
                DataSourceType::MySQL => format!("TIMESTAMP '{}'", dt),
                _ => format!("'{}'", dt),
            },
        }
    }

    /// 生成二元操作符
    fn generate_binary_op(&self, op: &BinaryOperator) -> &str {
        match op {
            BinaryOperator::Add => "+",
            BinaryOperator::Subtract => "-",
            BinaryOperator::Multiply => "*",
            BinaryOperator::Divide => "/",
            BinaryOperator::Modulo => "%",
            BinaryOperator::Equal => "=",
            BinaryOperator::NotEqual => "<>",
            BinaryOperator::GreaterThan => ">",
            BinaryOperator::GreaterThanOrEqual => ">=",
            BinaryOperator::LessThan => "<",
            BinaryOperator::LessThanOrEqual => "<=",
            BinaryOperator::And => "AND",
            BinaryOperator::Or => "OR",
            BinaryOperator::Concat => "||",
            BinaryOperator::Like => "LIKE",
            BinaryOperator::ILike => "ILIKE",
            BinaryOperator::In => "IN",
            BinaryOperator::NotIn => "NOT IN",
        }
    }

    /// 生成一元操作符
    fn generate_unary_op(&self, op: &UnaryOperator) -> &str {
        match op {
            UnaryOperator::Positive => "+",
            UnaryOperator::Negative => "-",
            UnaryOperator::Not => "NOT ",
            UnaryOperator::IsNull => "IS NULL ",
            UnaryOperator::IsNotNull => "IS NOT NULL ",
        }
    }

    /// 生成 ORDER BY
    fn generate_order_by(&self, order_by: &OrderBy) -> String {
        let direction = match order_by.direction {
            SortDirection::Asc => "ASC",
            SortDirection::Desc => "DESC",
        };
        let nulls = if order_by.nulls_first {
            "NULLS FIRST"
        } else {
            "NULLS LAST"
        };
        format!("{} {} {}", self.generate_expr(&order_by.expr), direction, nulls)
    }

    /// 生成 INSERT 语句
    fn generate_insert(&self, stmt: &InsertStatement) -> String {
        let mut sql = format!("INSERT INTO {} ({}) VALUES ", stmt.table, stmt.columns.join(", "));

        if let Some(select) = &stmt.select {
            sql.push_str(&self.generate_select(select));
        } else {
            let rows = stmt
                .values
                .iter()
                .map(|row| {
                    let values = row.iter().map(|v| self.generate_expr(v)).collect::<Vec<_>>().join(", ");
                    format!("({})", values)
                })
                .collect::<Vec<_>>()
                .join(", ");
            sql.push_str(&rows);
        }

        sql
    }

    /// 生成 UPDATE 语句
    fn generate_update(&self, stmt: &UpdateStatement) -> String {
        let mut sql = format!("UPDATE {} SET ", stmt.table);

        let assignments = stmt
            .assignments
            .iter()
            .map(|(col, expr)| format!("{} = {}", col, self.generate_expr(expr)))
            .collect::<Vec<_>>()
            .join(", ");
        sql.push_str(&assignments);

        if let Some(where_clause) = &stmt.where_clause {
            sql.push_str(&format!(" WHERE {}", self.generate_expr(where_clause)));
        }

        sql
    }

    /// 生成 DELETE 语句
    fn generate_delete(&self, stmt: &DeleteStatement) -> String {
        let mut sql = format!("DELETE FROM {}", stmt.table);

        if let Some(where_clause) = &stmt.where_clause {
            sql.push_str(&format!(" WHERE {}", self.generate_expr(where_clause)));
        }

        sql
    }
}

impl Default for SqlGenerator {
    fn default() -> Self {
        Self::new(DataSourceType::PostgreSQL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_select() {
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

        let generator = SqlGenerator::new(DataSourceType::PostgreSQL);
        let sql = generator.generate(&stmt);

        assert!(sql.contains("SELECT id"));
        assert!(sql.contains("FROM users"));
    }

    #[test]
    fn test_select_with_where() {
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

        let generator = SqlGenerator::new(DataSourceType::PostgreSQL);
        let sql = generator.generate(&stmt);

        assert!(sql.contains("WHERE (age > 18)"));
    }

    #[test]
    fn test_select_with_join() {
        let stmt = SqlStatement::Select(SelectStatement {
            distinct: false,
            columns: vec![SelectItem::Wildcard],
            from: TableReference::Table("users".to_string()),
            joins: vec![Join {
                join_type: JoinType::Left,
                table: TableReference::Table("orders".to_string()),
                on: Some(Expr::BinaryOp {
                    left: Box::new(Expr::QualifiedColumn { table: "users".to_string(), name: "id".to_string() }),
                    op: BinaryOperator::Equal,
                    right: Box::new(Expr::QualifiedColumn { table: "orders".to_string(), name: "user_id".to_string() }),
                }),
                using: vec![],
            }],
            where_clause: None,
            group_by: vec![],
            having: None,
            order_by: vec![],
            limit: None,
            offset: None,
        });

        let generator = SqlGenerator::new(DataSourceType::PostgreSQL);
        let sql = generator.generate(&stmt);

        assert!(sql.contains("LEFT JOIN orders"));
        // BinaryOp 表达式会被括号包裹
        assert!(sql.contains("ON (users.id = orders.user_id)"));
    }

    #[test]
    fn test_aggregate() {
        let stmt = SqlStatement::Select(SelectStatement {
            distinct: false,
            columns: vec![
                SelectItem::ExprWithAlias {
                    expr: Expr::Aggregate {
                        name: "COUNT".to_string(),
                        args: vec![Expr::Wildcard],
                        distinct: false,
                    },
                    alias: "total".to_string(),
                },
            ],
            from: TableReference::Table("users".to_string()),
            joins: vec![],
            where_clause: None,
            group_by: vec![],
            having: None,
            order_by: vec![],
            limit: None,
            offset: None,
        });

        let generator = SqlGenerator::new(DataSourceType::PostgreSQL);
        let sql = generator.generate(&stmt);

        assert!(sql.contains("COUNT(*) AS total"));
    }
}
