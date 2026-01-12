//! SQL 解析器
//!
//! 将 SQL 字符串解析为抽象语法树 (AST)。

use super::models::*;

/// SQL 解析器
pub struct SqlParser {
    input: String,
    position: usize,
    dialect: DataSourceType,
}

/// 解析错误
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("未预期的输入: {0}")]
    Unexpected(String),
    #[error("语法错误: 期望 {0}, 找到 {1}")]
    Expected(String, String),
    #[error("无效的 SQL: {0}")]
    Invalid(String),
    #[error("不支持的功能: {0}")]
    Unsupported(String),
}

impl SqlParser {
    /// 创建解析器
    pub fn new(input: &str) -> Self {
        Self {
            input: input.to_string(),
            position: 0,
            dialect: DataSourceType::PostgreSQL,
        }
    }

    /// 创建指定方言的解析器
    pub fn with_dialect(input: &str, dialect: DataSourceType) -> Self {
        Self {
            input: input.to_string(),
            position: 0,
            dialect,
        }
    }

    /// 解析 SQL 语句
    pub fn parse(&mut self) -> Result<SqlStatement, ParseError> {
        self.skip_whitespace();

        if self.input.starts_with("SELECT") {
            self.parse_select()
        } else {
            Err(ParseError::Invalid("Only SELECT statements are supported".to_string()))
        }
    }

    /// 解析 SELECT 语句
    fn parse_select(&mut self) -> Result<SqlStatement, ParseError> {
        self.expect_keyword("SELECT")?;

        let distinct = self.peek_keyword("DISTINCT");
        if distinct {
            self.skip_keyword();
        }

        let columns = self.parse_select_items()?;

        self.expect_keyword("FROM")?;
        let from = self.parse_table_reference()?;

        let mut joins = vec![];
        while self.peek_any_keyword(&["INNER", "LEFT", "RIGHT", "FULL", "CROSS", "JOIN"]) {
            joins.push(self.parse_join()?);
        }

        let where_clause = if self.peek_keyword("WHERE") {
            self.skip_keyword();
            Some(self.parse_expr()?)
        } else {
            None
        };

        let group_by = if self.peek_keyword("GROUP") {
            self.skip_keyword();
            self.expect_keyword("BY")?;
            self.parse_expr_list()?
        } else {
            vec![]
        };

        let having = if self.peek_keyword("HAVING") {
            self.skip_keyword();
            Some(self.parse_expr()?)
        } else {
            None
        };

        let order_by = if self.peek_keyword("ORDER") {
            self.skip_keyword();
            self.expect_keyword("BY")?;
            self.parse_order_by_list()?
        } else {
            vec![]
        };

        let limit = if self.peek_keyword("LIMIT") {
            self.skip_keyword();
            Some(self.parse_number()?)
        } else {
            None
        };

        let offset = if self.peek_keyword("OFFSET") {
            self.skip_keyword();
            Some(self.parse_number()?)
        } else {
            None
        };

        Ok(SqlStatement::Select(SelectStatement {
            distinct,
            columns,
            from,
            joins,
            where_clause,
            group_by,
            having,
            order_by,
            limit,
            offset,
        }))
    }

    /// 跳过空白字符
    fn skip_whitespace(&mut self) {
        while self.position < self.input.len() && self.input[self.position..].starts_with(char::is_whitespace) {
            self.position += 1;
        }
    }

    /// 检查并跳过关键字
    fn peek_keyword(&mut self, keyword: &str) -> bool {
        let start = self.position;
        self.skip_whitespace();
        let result = self.input[self.position..].starts_with(keyword);
        if result {
            let next_char = self
                .input
                .chars()
                .nth(self.position + keyword.len());
            let is_end = next_char
                .map(|c| c.is_whitespace() || c == ',' || c == ')' || c == '\n')
                .unwrap_or(true);

            if !is_end {
                self.position = start;
                return false;
            }
        }
        self.position = start;
        result
    }

    /// 跳过关键字
    fn skip_keyword(&mut self) {
        self.skip_whitespace();
        while self.position < self.input.len() && self.input[self.position..].starts_with(char::is_alphanumeric) {
            self.position += 1;
        }
    }

    /// 检查是否包含任意关键字
    fn peek_any_keyword(&mut self, keywords: &[&str]) -> bool {
        for k in keywords {
            if self.peek_keyword(k) {
                return true;
            }
        }
        false
    }

    /// 期望关键字
    fn expect_keyword(&mut self, keyword: &str) -> Result<(), ParseError> {
        if !self.peek_keyword(keyword) {
            return Err(ParseError::Expected(keyword.to_string(), self.input.clone()));
        }
        self.skip_keyword();
        Ok(())
    }

    /// 解析 SELECT 列项
    fn parse_select_items(&mut self) -> Result<Vec<SelectItem>, ParseError> {
        let mut items = vec![];

        loop {
            items.push(self.parse_select_item()?);

            if !self.peek_comma() {
                break;
            }
            self.skip_comma();
        }

        Ok(items)
    }

    /// 解析单个 SELECT 列项
    fn parse_select_item(&mut self) -> Result<SelectItem, ParseError> {
        self.skip_whitespace();

        if self.input[self.position..].starts_with('*') {
            self.position += 1;
            return Ok(SelectItem::Wildcard);
        }

        let expr = self.parse_expr()?;

        if self.peek_keyword("AS") {
            self.skip_keyword();
            let alias = self.parse_identifier()?;
            Ok(SelectItem::ExprWithAlias { expr, alias })
        } else {
            Ok(SelectItem::Expr(expr))
        }
    }

    /// 解析表引用
    fn parse_table_reference(&mut self) -> Result<TableReference, ParseError> {
        let name = self.parse_identifier()?;

        if self.peek_keyword("AS") || !self.input[self.position..].starts_with(|c: char| c.is_whitespace() || c == ',' || c == ')') {
            self.skip_whitespace();
            let alias = self.parse_identifier()?;
            return Ok(TableReference::TableWithAlias { name, alias });
        }

        Ok(TableReference::Table(name))
    }

    /// 解析 JOIN
    fn parse_join(&mut self) -> Result<Join, ParseError> {
        let join_type = if self.peek_keyword("INNER") {
            self.skip_keyword();
            self.expect_keyword("JOIN")?;
            JoinType::Inner
        } else if self.peek_keyword("LEFT") {
            self.skip_keyword();
            if self.peek_keyword("OUTER") {
                self.skip_keyword();
            }
            self.expect_keyword("JOIN")?;
            JoinType::Left
        } else if self.peek_keyword("RIGHT") {
            self.skip_keyword();
            if self.peek_keyword("OUTER") {
                self.skip_keyword();
            }
            self.expect_keyword("JOIN")?;
            JoinType::Right
        } else if self.peek_keyword("FULL") {
            self.skip_keyword();
            if self.peek_keyword("OUTER") {
                self.skip_keyword();
            }
            self.expect_keyword("JOIN")?;
            JoinType::Full
        } else if self.peek_keyword("CROSS") {
            self.skip_keyword();
            self.expect_keyword("JOIN")?;
            JoinType::Cross
        } else {
            self.expect_keyword("JOIN")?;
            JoinType::Inner
        };

        let table = self.parse_table_reference()?;

        let (on, using) = if self.peek_keyword("ON") {
            self.skip_keyword();
            (Some(self.parse_expr()?), vec![])
        } else if self.peek_keyword("USING") {
            self.skip_keyword();
            (None, vec![])
        } else {
            (None, vec![])
        };

        Ok(Join { join_type, table, on, using })
    }

    /// 解析表达式
    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        self.parse_or_expr()
    }

    /// 解析 OR 表达式
    fn parse_or_expr(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_and_expr()?;

        while self.peek_keyword("OR") {
            self.skip_keyword();
            let right = self.parse_and_expr()?;
            expr = Expr::BinaryOp {
                left: Box::new(expr),
                op: BinaryOperator::Or,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    /// 解析 AND 表达式
    fn parse_and_expr(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_comparison_expr()?;

        while self.peek_keyword("AND") {
            self.skip_keyword();
            let right = self.parse_comparison_expr()?;
            expr = Expr::BinaryOp {
                left: Box::new(expr),
                op: BinaryOperator::And,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    /// 解析比较表达式
    fn parse_comparison_expr(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_additive_expr()?;

        if let Some(op) = self.maybe_comparison_operator()? {
            let right = self.parse_additive_expr()?;
            expr = Expr::BinaryOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    /// 解析加法表达式
    fn parse_additive_expr(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_multiplicative_expr()?;

        while self.peek_any_operator(&['+', '-']) {
            let op_char = self.input.chars().nth(self.position);
            if op_char == Some('+') {
                self.position += 1;
                let right = self.parse_multiplicative_expr()?;
                expr = Expr::BinaryOp {
                    left: Box::new(expr),
                    op: BinaryOperator::Add,
                    right: Box::new(right),
                };
            } else if op_char == Some('-') {
                self.position += 1;
                let right = self.parse_multiplicative_expr()?;
                expr = Expr::BinaryOp {
                    left: Box::new(expr),
                    op: BinaryOperator::Subtract,
                    right: Box::new(right),
                };
            } else {
                break;
            }
        }

        Ok(expr)
    }

    /// 解析乘法表达式
    fn parse_multiplicative_expr(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_unary_expr()?;

        while self.peek_any_operator(&['*', '/']) {
            let op_char = self.input.chars().nth(self.position);
            if op_char == Some('*') {
                self.position += 1;
                let right = self.parse_unary_expr()?;
                expr = Expr::BinaryOp {
                    left: Box::new(expr),
                    op: BinaryOperator::Multiply,
                    right: Box::new(right),
                };
            } else if op_char == Some('/') {
                self.position += 1;
                let right = self.parse_unary_expr()?;
                expr = Expr::BinaryOp {
                    left: Box::new(expr),
                    op: BinaryOperator::Divide,
                    right: Box::new(right),
                };
            } else {
                break;
            }
        }

        Ok(expr)
    }

    /// 解析一元表达式
    fn parse_unary_expr(&mut self) -> Result<Expr, ParseError> {
        self.skip_whitespace();

        let op_char = self.input.chars().nth(self.position);

        if op_char == Some('+') {
            self.position += 1;
            return Ok(Expr::UnaryOp {
                op: UnaryOperator::Positive,
                expr: Box::new(self.parse_unary_expr()?),
            });
        } else if op_char == Some('-') {
            self.position += 1;
            return Ok(Expr::UnaryOp {
                op: UnaryOperator::Negative,
                expr: Box::new(self.parse_unary_expr()?),
            });
        } else if self.peek_keyword("NOT") {
            self.skip_keyword();
            return Ok(Expr::UnaryOp {
                op: UnaryOperator::Not,
                expr: Box::new(self.parse_unary_expr()?),
            });
        }

        self.parse_primary_expr()
    }

    /// 解析基本表达式
    fn parse_primary_expr(&mut self) -> Result<Expr, ParseError> {
        self.skip_whitespace();

        if self.input[self.position..].starts_with('(') {
            self.position += 1;
            let expr = self.parse_expr()?;
            if self.input[self.position..].starts_with(')') {
                self.position += 1;
            }
            return Ok(Expr::Parenthesized(Box::new(expr)));
        }

        if self.input[self.position..].starts_with('\'') {
            return Ok(Expr::Literal(self.parse_string_literal()?));
        }

        let next_char = self.input.chars().nth(self.position);
        if next_char.map(|c| c.is_ascii_digit()).unwrap_or(false) {
            return Ok(Expr::Literal(self.parse_number_literal()?));
        }

        if self.peek_keyword("NULL") {
            self.skip_keyword();
            return Ok(Expr::Literal(Literal::Null));
        }

        if self.peek_keyword("TRUE") {
            self.skip_keyword();
            return Ok(Expr::Literal(Literal::Boolean(true)));
        }

        if self.peek_keyword("FALSE") {
            self.skip_keyword();
            return Ok(Expr::Literal(Literal::Boolean(false)));
        }

        if self.peek_keyword("CASE") {
            return self.parse_case_expr();
        }

        if self.peek_keyword("CAST") {
            return self.parse_cast_expr();
        }

        let name = self.parse_identifier()?;
        self.parse_function_or_column(name)
    }

    /// 解析 CASE 表达式
    fn parse_case_expr(&mut self) -> Result<Expr, ParseError> {
        self.expect_keyword("CASE")?;

        let mut cases = vec![];
        while self.peek_keyword("WHEN") {
            self.skip_keyword();
            let cond = self.parse_expr()?;
            self.expect_keyword("THEN")?;
            let result = self.parse_expr()?;
            cases.push((cond, result));
        }

        let else_expr = if self.peek_keyword("ELSE") {
            self.skip_keyword();
            Some(Box::new(self.parse_expr()?))
        } else {
            None
        };

        self.expect_keyword("END")?;

        Ok(Expr::Case { cases, else_expr })
    }

    /// 解析 CAST 表达式
    fn parse_cast_expr(&mut self) -> Result<Expr, ParseError> {
        self.expect_keyword("CAST")?;

        if self.input[self.position..].starts_with('(') {
            self.position += 1;
        }

        let expr = self.parse_expr()?;
        self.expect_keyword("AS")?;
        let data_type = self.parse_identifier()?;

        if self.input[self.position..].starts_with(')') {
            self.position += 1;
        }

        Ok(Expr::Cast {
            expr: Box::new(expr),
            data_type,
        })
    }

    /// 解析函数或列
    fn parse_function_or_column(&mut self, name: String) -> Result<Expr, ParseError> {
        self.skip_whitespace();

        if self.input[self.position..].starts_with('(') {
            self.position += 1;
            let args = self.parse_expr_list()?;

            if self.input[self.position..].starts_with(')') {
                self.position += 1;
            }

            let is_aggregate = matches!(
                name.as_str(),
                "COUNT" | "SUM" | "AVG" | "MIN" | "MAX" | "STDDEV" | "VARIANCE"
            );

            if is_aggregate {
                Ok(Expr::Aggregate {
                    name,
                    args,
                    distinct: false,
                })
            } else {
                Ok(Expr::Function { name, args })
            }
        } else if self.input[self.position..].starts_with('.') {
            self.position += 1;
            let column = self.parse_identifier()?;
            Ok(Expr::QualifiedColumn { table: name, name: column })
        } else {
            Ok(Expr::Column { name })
        }
    }

    /// 解析表达式列表
    fn parse_expr_list(&mut self) -> Result<Vec<Expr>, ParseError> {
        let mut exprs = vec![];

        loop {
            self.skip_whitespace();
            if self.input[self.position..].starts_with(')') {
                break;
            }

            exprs.push(self.parse_expr()?);

            if !self.peek_comma() {
                break;
            }
            self.skip_comma();
        }

        Ok(exprs)
    }

    /// 解析 ORDER BY 列表
    fn parse_order_by_list(&mut self) -> Result<Vec<OrderBy>, ParseError> {
        let mut orders = vec![];

        loop {
            let expr = self.parse_expr()?;

            let direction = if self.peek_keyword("DESC") {
                self.skip_keyword();
                SortDirection::Desc
            } else if self.peek_keyword("ASC") {
                self.skip_keyword();
                SortDirection::Asc
            } else {
                SortDirection::Asc
            };

            let nulls_first = if self.peek_keyword("NULLS") {
                self.skip_keyword();
                if self.peek_keyword("FIRST") {
                    self.skip_keyword();
                    true
                } else if self.peek_keyword("LAST") {
                    self.skip_keyword();
                    false
                } else {
                    false
                }
            } else {
                false
            };

            orders.push(OrderBy {
                expr,
                direction,
                nulls_first,
            });

            if !self.peek_comma() {
                break;
            }
            self.skip_comma();
        }

        Ok(orders)
    }

    /// 尝试解析比较操作符
    fn maybe_comparison_operator(&mut self) -> Result<Option<BinaryOperator>, ParseError> {
        self.skip_whitespace();

        if self.input[self.position..].starts_with('=') {
            self.position += 1;
            return Ok(Some(BinaryOperator::Equal));
        }

        if self.input[self.position..].starts_with('<') {
            if self.input[self.position..].starts_with("<=") {
                self.position += 2;
                return Ok(Some(BinaryOperator::LessThanOrEqual));
            } else if self.input[self.position..].starts_with("<>") {
                self.position += 2;
                return Ok(Some(BinaryOperator::NotEqual));
            } else {
                self.position += 1;
                return Ok(Some(BinaryOperator::LessThan));
            }
        }

        if self.input[self.position..].starts_with('>') {
            if self.input[self.position..].starts_with(">=") {
                self.position += 2;
                return Ok(Some(BinaryOperator::GreaterThanOrEqual));
            } else {
                self.position += 1;
                return Ok(Some(BinaryOperator::GreaterThan));
            }
        }

        if self.peek_keyword("LIKE") {
            self.skip_keyword();
            return Ok(Some(BinaryOperator::Like));
        }

        if self.peek_keyword("IN") {
            self.skip_keyword();
            return Ok(Some(BinaryOperator::In));
        }

        Ok(None)
    }

    /// 解析标识符
    fn parse_identifier(&mut self) -> Result<String, ParseError> {
        self.skip_whitespace();

        if self.input[self.position..].starts_with('"') {
            self.position += 1;
            let mut identifier = String::new();
            while self.position < self.input.len() && self.input.chars().nth(self.position) != Some('"') {
                if let Some(c) = self.input.chars().nth(self.position) {
                    identifier.push(c);
                    self.position += 1;
                }
            }
            if self.input[self.position..].starts_with('"') {
                self.position += 1;
            }
            return Ok(identifier);
        }

        let mut identifier = String::new();
        while self.position < self.input.len() {
            let c = self.input.chars().nth(self.position);
            if c.map(|ch| ch.is_alphanumeric() || ch == '_').unwrap_or(false) {
                identifier.push(c.unwrap());
                self.position += 1;
            } else {
                break;
            }
        }

        Ok(identifier)
    }

    /// 解析字符串字面值
    fn parse_string_literal(&mut self) -> Result<Literal, ParseError> {
        if self.input[self.position..].starts_with('\'') {
            self.position += 1;
        }

        let mut s = String::new();
        while self.position < self.input.len() {
            let c = self.input.chars().nth(self.position);
            if c == Some('\'') {
                self.position += 1;
                break;
            } else if c == Some('\\') {
                self.position += 1;
                if let Some(next) = self.input.chars().nth(self.position) {
                    s.push(next);
                    self.position += 1;
                }
            } else if let Some(char) = c {
                s.push(char);
                self.position += 1;
            }
        }

        Ok(Literal::String(s))
    }

    /// 解析数字字面值
    fn parse_number_literal(&mut self) -> Result<Literal, ParseError> {
        let mut num_str = String::new();
        let mut has_decimal = false;

        while self.position < self.input.len() {
            let c = self.input.chars().nth(self.position);
            if c.map(|ch| ch.is_ascii_digit()).unwrap_or(false) {
                num_str.push(c.unwrap());
                self.position += 1;
            } else if c == Some('.') && !has_decimal {
                has_decimal = true;
                num_str.push('.');
                self.position += 1;
            } else {
                break;
            }
        }

        if has_decimal {
            Ok(Literal::Float(num_str.parse().unwrap_or(0.0)))
        } else {
            Ok(Literal::Integer(num_str.parse().unwrap_or(0)))
        }
    }

    /// 解析数字
    fn parse_number(&mut self) -> Result<u64, ParseError> {
        let mut num_str = String::new();

        while self.position < self.input.len() {
            let c = self.input.chars().nth(self.position);
            if c.map(|ch| ch.is_ascii_digit()).unwrap_or(false) {
                num_str.push(c.unwrap());
                self.position += 1;
            } else {
                break;
            }
        }

        num_str
            .parse()
            .map_err(|_| ParseError::Invalid(format!("无效的数字: {}", num_str)))
    }

    /// 检查是否是逗号
    fn peek_comma(&self) -> bool {
        self.input[self.position..].starts_with(',')
    }

    /// 跳过逗号
    fn skip_comma(&mut self) {
        if self.input[self.position..].starts_with(',') {
            self.position += 1;
        }
    }

    /// 检查是否包含任意操作符
    fn peek_any_operator(&self, ops: &[char]) -> bool {
        ops.iter().any(|&op| {
            self.position < self.input.len()
                && self.input.chars().nth(self.position) == Some(op)
        })
    }
}

impl Default for SqlParser {
    fn default() -> Self {
        Self {
            input: String::new(),
            position: 0,
            dialect: DataSourceType::PostgreSQL,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_select() {
        let mut parser = SqlParser::new("SELECT id FROM users");
        let stmt = parser.parse().unwrap();

        assert!(matches!(stmt, SqlStatement::Select(_)));
    }

    #[test]
    fn test_parse_select_with_where() {
        let mut parser = SqlParser::new("SELECT * FROM users WHERE age > 18");
        let stmt = parser.parse().unwrap();

        if let SqlStatement::Select(select) = stmt {
            assert!(select.where_clause.is_some());
        } else {
            panic!("Expected SELECT statement");
        }
    }
}
