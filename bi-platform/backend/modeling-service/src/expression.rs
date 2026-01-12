//! 表达式引擎
//!
//! 提供计算字段表达式的解析、验证和计算能力。
//!
//! ## 支持的表达式类型
//!
//! - **算术运算**: +, -, *, /, %
//! - **比较运算**: =, <>, <, >, <=, >=
//! - **逻辑运算**: AND, OR, NOT
//! - **函数调用**: 数学函数、字符串函数、日期函数、聚合函数
//! - **条件表达式**: IF, CASE WHEN
//! - **字段引用**: [表名].[字段名] 或 字段名

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// 表达式解析错误
#[derive(Debug, Error)]
pub enum ExpressionError {
    #[error("语法错误: {0}")]
    SyntaxError(String),
    #[error("未知字段: {0}")]
    UnknownField(String),
    #[error("未知函数: {0}")]
    UnknownFunction(String),
    #[error("类型错误: {0}")]
    TypeError(String),
    #[error("参数错误: {0}")]
    ArgumentError(String),
    #[error("除零错误")]
    DivisionByZero,
    #[error("计算错误: {0}")]
    EvaluationError(String),
}

/// 表达式值
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Date(String),
    DateTime(String),
    Array(Vec<Value>),
}

impl Value {
    /// 转换为布尔值
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Boolean(b) => Some(*b),
            Value::Integer(i) => Some(*i != 0),
            Value::Float(f) => Some(*f != 0.0),
            Value::String(s) => Some(!s.is_empty()),
            Value::Null => Some(false),
            _ => None,
        }
    }

    /// 转换为浮点数
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Integer(i) => Some(*i as f64),
            Value::Float(f) => Some(*f),
            Value::String(s) => s.parse().ok(),
            _ => None,
        }
    }

    /// 转换为整数
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Integer(i) => Some(*i),
            Value::Float(f) => Some(*f as i64),
            Value::String(s) => s.parse().ok(),
            _ => None,
        }
    }

    /// 转换为字符串
    pub fn as_string(&self) -> String {
        match self {
            Value::Null => "NULL".to_string(),
            Value::Boolean(b) => b.to_string(),
            Value::Integer(i) => i.to_string(),
            Value::Float(f) => f.to_string(),
            Value::String(s) => s.clone(),
            Value::Date(d) => d.clone(),
            Value::DateTime(dt) => dt.clone(),
            Value::Array(arr) => format!(
                "[{}]",
                arr.iter()
                    .map(|v| v.as_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }

    /// 是否为空
    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }
}

/// 表达式 AST 节点
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expression {
    /// 字面值
    Literal(Value),
    /// 字段引用
    Field { table: Option<String>, name: String },
    /// 二元运算
    BinaryOp {
        op: BinaryOperator,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    /// 一元运算
    UnaryOp {
        op: UnaryOperator,
        expr: Box<Expression>,
    },
    /// 函数调用
    Function {
        name: String,
        args: Vec<Expression>,
    },
    /// IF 条件
    If {
        condition: Box<Expression>,
        then_expr: Box<Expression>,
        else_expr: Box<Expression>,
    },
    /// CASE WHEN
    Case {
        cases: Vec<(Expression, Expression)>,
        else_expr: Option<Box<Expression>>,
    },
    /// IN 列表
    In {
        expr: Box<Expression>,
        list: Vec<Expression>,
        negated: bool,
    },
    /// BETWEEN
    Between {
        expr: Box<Expression>,
        low: Box<Expression>,
        high: Box<Expression>,
        negated: bool,
    },
    /// IS NULL
    IsNull {
        expr: Box<Expression>,
        negated: bool,
    },
    /// 括号表达式
    Parenthesized(Box<Expression>),
}

/// 二元运算符
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum BinaryOperator {
    // 算术运算
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    // 比较运算
    Equal,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    // 逻辑运算
    And,
    Or,
    // 字符串运算
    Concat,
    Like,
}

/// 一元运算符
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum UnaryOperator {
    Negative,
    Not,
}

/// 表达式解析器
pub struct ExpressionParser {
    input: String,
    position: usize,
}

impl ExpressionParser {
    /// 创建解析器
    pub fn new(input: &str) -> Self {
        Self {
            input: input.to_string(),
            position: 0,
        }
    }

    /// 解析表达式
    pub fn parse(&mut self) -> Result<Expression, ExpressionError> {
        self.skip_whitespace();
        let expr = self.parse_or_expr()?;
        self.skip_whitespace();

        if self.position < self.input.len() {
            return Err(ExpressionError::SyntaxError(format!(
                "意外的字符: '{}'",
                &self.input[self.position..]
            )));
        }

        Ok(expr)
    }

    /// 解析 OR 表达式
    fn parse_or_expr(&mut self) -> Result<Expression, ExpressionError> {
        let mut left = self.parse_and_expr()?;

        while self.match_keyword("OR") {
            let right = self.parse_and_expr()?;
            left = Expression::BinaryOp {
                op: BinaryOperator::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    /// 解析 AND 表达式
    fn parse_and_expr(&mut self) -> Result<Expression, ExpressionError> {
        let mut left = self.parse_not_expr()?;

        while self.match_keyword("AND") {
            let right = self.parse_not_expr()?;
            left = Expression::BinaryOp {
                op: BinaryOperator::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    /// 解析 NOT 表达式
    fn parse_not_expr(&mut self) -> Result<Expression, ExpressionError> {
        if self.match_keyword("NOT") {
            let expr = self.parse_not_expr()?;
            return Ok(Expression::UnaryOp {
                op: UnaryOperator::Not,
                expr: Box::new(expr),
            });
        }
        self.parse_comparison_expr()
    }

    /// 解析比较表达式
    fn parse_comparison_expr(&mut self) -> Result<Expression, ExpressionError> {
        let left = self.parse_additive_expr()?;

        self.skip_whitespace();

        // IS NULL / IS NOT NULL
        if self.match_keyword("IS") {
            let negated = self.match_keyword("NOT");
            if self.match_keyword("NULL") {
                return Ok(Expression::IsNull {
                    expr: Box::new(left),
                    negated,
                });
            }
            return Err(ExpressionError::SyntaxError("期望 NULL".to_string()));
        }

        // IN / NOT IN
        let negated = self.match_keyword("NOT");
        if self.match_keyword("IN") {
            self.expect_char('(')?;
            let list = self.parse_expr_list()?;
            self.expect_char(')')?;
            return Ok(Expression::In {
                expr: Box::new(left),
                list,
                negated,
            });
        }

        // BETWEEN / NOT BETWEEN
        if self.match_keyword("BETWEEN") {
            let low = self.parse_additive_expr()?;
            if !self.match_keyword("AND") {
                return Err(ExpressionError::SyntaxError("BETWEEN 需要 AND".to_string()));
            }
            let high = self.parse_additive_expr()?;
            return Ok(Expression::Between {
                expr: Box::new(left),
                low: Box::new(low),
                high: Box::new(high),
                negated,
            });
        }

        // LIKE / NOT LIKE
        if self.match_keyword("LIKE") {
            let right = self.parse_additive_expr()?;
            return Ok(Expression::BinaryOp {
                op: BinaryOperator::Like,
                left: Box::new(if negated {
                    Expression::UnaryOp {
                        op: UnaryOperator::Not,
                        expr: Box::new(left),
                    }
                } else {
                    left
                }),
                right: Box::new(right),
            });
        }

        // 如果有 NOT 但没有匹配后续关键字，报错
        if negated {
            return Err(ExpressionError::SyntaxError(
                "NOT 后应跟 IN, BETWEEN 或 LIKE".to_string(),
            ));
        }

        // 比较运算符
        if let Some(op) = self.match_comparison_op() {
            let right = self.parse_additive_expr()?;
            return Ok(Expression::BinaryOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            });
        }

        Ok(left)
    }

    /// 解析加法表达式
    fn parse_additive_expr(&mut self) -> Result<Expression, ExpressionError> {
        let mut left = self.parse_multiplicative_expr()?;

        loop {
            self.skip_whitespace();
            if self.match_char('+') {
                let right = self.parse_multiplicative_expr()?;
                left = Expression::BinaryOp {
                    op: BinaryOperator::Add,
                    left: Box::new(left),
                    right: Box::new(right),
                };
            } else if self.match_char('-') {
                let right = self.parse_multiplicative_expr()?;
                left = Expression::BinaryOp {
                    op: BinaryOperator::Subtract,
                    left: Box::new(left),
                    right: Box::new(right),
                };
            } else if self.match_keyword("||") || self.match_keyword("CONCAT") {
                let right = self.parse_multiplicative_expr()?;
                left = Expression::BinaryOp {
                    op: BinaryOperator::Concat,
                    left: Box::new(left),
                    right: Box::new(right),
                };
            } else {
                break;
            }
        }

        Ok(left)
    }

    /// 解析乘法表达式
    fn parse_multiplicative_expr(&mut self) -> Result<Expression, ExpressionError> {
        let mut left = self.parse_unary_expr()?;

        loop {
            self.skip_whitespace();
            if self.match_char('*') {
                let right = self.parse_unary_expr()?;
                left = Expression::BinaryOp {
                    op: BinaryOperator::Multiply,
                    left: Box::new(left),
                    right: Box::new(right),
                };
            } else if self.match_char('/') {
                let right = self.parse_unary_expr()?;
                left = Expression::BinaryOp {
                    op: BinaryOperator::Divide,
                    left: Box::new(left),
                    right: Box::new(right),
                };
            } else if self.match_char('%') {
                let right = self.parse_unary_expr()?;
                left = Expression::BinaryOp {
                    op: BinaryOperator::Modulo,
                    left: Box::new(left),
                    right: Box::new(right),
                };
            } else {
                break;
            }
        }

        Ok(left)
    }

    /// 解析一元表达式
    fn parse_unary_expr(&mut self) -> Result<Expression, ExpressionError> {
        self.skip_whitespace();

        if self.match_char('-') {
            let expr = self.parse_unary_expr()?;
            return Ok(Expression::UnaryOp {
                op: UnaryOperator::Negative,
                expr: Box::new(expr),
            });
        }

        if self.match_char('+') {
            return self.parse_unary_expr();
        }

        self.parse_primary_expr()
    }

    /// 解析基本表达式
    fn parse_primary_expr(&mut self) -> Result<Expression, ExpressionError> {
        self.skip_whitespace();

        // 括号表达式
        if self.match_char('(') {
            let expr = self.parse_or_expr()?;
            self.expect_char(')')?;
            return Ok(Expression::Parenthesized(Box::new(expr)));
        }

        // IF 表达式
        if self.match_keyword("IF") {
            self.expect_char('(')?;
            let condition = self.parse_or_expr()?;
            self.expect_char(',')?;
            let then_expr = self.parse_or_expr()?;
            self.expect_char(',')?;
            let else_expr = self.parse_or_expr()?;
            self.expect_char(')')?;
            return Ok(Expression::If {
                condition: Box::new(condition),
                then_expr: Box::new(then_expr),
                else_expr: Box::new(else_expr),
            });
        }

        // CASE WHEN
        if self.match_keyword("CASE") {
            let mut cases = vec![];
            while self.match_keyword("WHEN") {
                let condition = self.parse_or_expr()?;
                if !self.match_keyword("THEN") {
                    return Err(ExpressionError::SyntaxError("CASE WHEN 需要 THEN".to_string()));
                }
                let result = self.parse_or_expr()?;
                cases.push((condition, result));
            }

            let else_expr = if self.match_keyword("ELSE") {
                Some(Box::new(self.parse_or_expr()?))
            } else {
                None
            };

            if !self.match_keyword("END") {
                return Err(ExpressionError::SyntaxError("CASE 需要 END".to_string()));
            }

            return Ok(Expression::Case { cases, else_expr });
        }

        // NULL
        if self.match_keyword("NULL") {
            return Ok(Expression::Literal(Value::Null));
        }

        // TRUE / FALSE
        if self.match_keyword("TRUE") {
            return Ok(Expression::Literal(Value::Boolean(true)));
        }
        if self.match_keyword("FALSE") {
            return Ok(Expression::Literal(Value::Boolean(false)));
        }

        // 字符串字面值
        if self.peek_char() == Some('\'') {
            return Ok(Expression::Literal(Value::String(self.parse_string()?)));
        }

        // 数字字面值
        if self.peek_char().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            return self.parse_number();
        }

        // 方括号字段引用 [table].[field]
        if self.peek_char() == Some('[') {
            return self.parse_bracketed_field();
        }

        // 标识符 (函数调用或字段引用)
        let name = self.parse_identifier()?;

        self.skip_whitespace();

        // 函数调用
        if self.peek_char() == Some('(') {
            self.position += 1;
            let args = if self.peek_char() == Some(')') {
                vec![]
            } else {
                self.parse_expr_list()?
            };
            self.expect_char(')')?;
            return Ok(Expression::Function { name, args });
        }

        // 字段引用 table.field
        if self.match_char('.') {
            let field_name = self.parse_identifier()?;
            return Ok(Expression::Field {
                table: Some(name),
                name: field_name,
            });
        }

        Ok(Expression::Field { table: None, name })
    }

    /// 解析表达式列表
    fn parse_expr_list(&mut self) -> Result<Vec<Expression>, ExpressionError> {
        let mut exprs = vec![];
        exprs.push(self.parse_or_expr()?);

        while self.match_char(',') {
            exprs.push(self.parse_or_expr()?);
        }

        Ok(exprs)
    }

    /// 解析字符串
    fn parse_string(&mut self) -> Result<String, ExpressionError> {
        self.expect_char('\'')?;
        let mut s = String::new();

        while self.position < self.input.len() {
            let c = self.input.chars().nth(self.position).unwrap();
            if c == '\'' {
                self.position += 1;
                // 转义的单引号
                if self.peek_char() == Some('\'') {
                    s.push('\'');
                    self.position += 1;
                } else {
                    break;
                }
            } else {
                s.push(c);
                self.position += 1;
            }
        }

        Ok(s)
    }

    /// 解析数字
    fn parse_number(&mut self) -> Result<Expression, ExpressionError> {
        let mut num_str = String::new();
        let mut has_decimal = false;

        while self.position < self.input.len() {
            let c = self.input.chars().nth(self.position).unwrap();
            if c.is_ascii_digit() {
                num_str.push(c);
                self.position += 1;
            } else if c == '.' && !has_decimal {
                has_decimal = true;
                num_str.push(c);
                self.position += 1;
            } else {
                break;
            }
        }

        if has_decimal {
            let f: f64 = num_str
                .parse()
                .map_err(|_| ExpressionError::SyntaxError(format!("无效的数字: {}", num_str)))?;
            Ok(Expression::Literal(Value::Float(f)))
        } else {
            let i: i64 = num_str
                .parse()
                .map_err(|_| ExpressionError::SyntaxError(format!("无效的数字: {}", num_str)))?;
            Ok(Expression::Literal(Value::Integer(i)))
        }
    }

    /// 解析方括号字段引用
    fn parse_bracketed_field(&mut self) -> Result<Expression, ExpressionError> {
        self.expect_char('[')?;
        let first = self.parse_bracketed_name()?;
        self.expect_char(']')?;

        if self.match_char('.') {
            self.expect_char('[')?;
            let second = self.parse_bracketed_name()?;
            self.expect_char(']')?;
            Ok(Expression::Field {
                table: Some(first),
                name: second,
            })
        } else {
            Ok(Expression::Field {
                table: None,
                name: first,
            })
        }
    }

    /// 解析方括号内的名称
    fn parse_bracketed_name(&mut self) -> Result<String, ExpressionError> {
        let mut name = String::new();
        while self.position < self.input.len() {
            let c = self.input.chars().nth(self.position).unwrap();
            if c == ']' {
                break;
            }
            name.push(c);
            self.position += 1;
        }
        if name.is_empty() {
            return Err(ExpressionError::SyntaxError("空的字段名".to_string()));
        }
        Ok(name)
    }

    /// 解析标识符
    fn parse_identifier(&mut self) -> Result<String, ExpressionError> {
        self.skip_whitespace();
        let mut name = String::new();

        while self.position < self.input.len() {
            let c = self.input.chars().nth(self.position).unwrap();
            if c.is_alphanumeric() || c == '_' {
                name.push(c);
                self.position += 1;
            } else {
                break;
            }
        }

        if name.is_empty() {
            return Err(ExpressionError::SyntaxError("期望标识符".to_string()));
        }

        Ok(name)
    }

    /// 跳过空白字符
    fn skip_whitespace(&mut self) {
        while self.position < self.input.len() {
            let c = self.input.chars().nth(self.position).unwrap();
            if c.is_whitespace() {
                self.position += 1;
            } else {
                break;
            }
        }
    }

    /// 查看下一个字符
    fn peek_char(&self) -> Option<char> {
        self.input.chars().nth(self.position)
    }

    /// 匹配并消费字符
    fn match_char(&mut self, expected: char) -> bool {
        self.skip_whitespace();
        if self.peek_char() == Some(expected) {
            self.position += 1;
            true
        } else {
            false
        }
    }

    /// 期望字符
    fn expect_char(&mut self, expected: char) -> Result<(), ExpressionError> {
        self.skip_whitespace();
        if self.peek_char() == Some(expected) {
            self.position += 1;
            Ok(())
        } else {
            Err(ExpressionError::SyntaxError(format!(
                "期望 '{}', 找到 '{:?}'",
                expected,
                self.peek_char()
            )))
        }
    }

    /// 匹配关键字
    fn match_keyword(&mut self, keyword: &str) -> bool {
        self.skip_whitespace();
        let remaining = &self.input[self.position..];

        if remaining.len() < keyword.len() {
            return false;
        }

        let potential = &remaining[..keyword.len()];
        if potential.eq_ignore_ascii_case(keyword) {
            // 确保后面不是字母数字
            let next_char = remaining.chars().nth(keyword.len());
            if next_char.map(|c| c.is_alphanumeric() || c == '_').unwrap_or(false) {
                return false;
            }
            self.position += keyword.len();
            return true;
        }

        false
    }

    /// 匹配比较运算符
    fn match_comparison_op(&mut self) -> Option<BinaryOperator> {
        self.skip_whitespace();
        let remaining = &self.input[self.position..];

        if remaining.starts_with("<=") {
            self.position += 2;
            return Some(BinaryOperator::LessThanOrEqual);
        }
        if remaining.starts_with(">=") {
            self.position += 2;
            return Some(BinaryOperator::GreaterThanOrEqual);
        }
        if remaining.starts_with("<>") || remaining.starts_with("!=") {
            self.position += 2;
            return Some(BinaryOperator::NotEqual);
        }
        if remaining.starts_with('<') {
            self.position += 1;
            return Some(BinaryOperator::LessThan);
        }
        if remaining.starts_with('>') {
            self.position += 1;
            return Some(BinaryOperator::GreaterThan);
        }
        if remaining.starts_with('=') {
            self.position += 1;
            return Some(BinaryOperator::Equal);
        }

        None
    }
}

/// 表达式求值上下文
pub struct EvaluationContext {
    /// 字段值映射
    fields: HashMap<String, Value>,
    /// 函数注册表
    functions: FunctionRegistry,
}

impl EvaluationContext {
    /// 创建新的求值上下文
    pub fn new() -> Self {
        Self {
            fields: HashMap::new(),
            functions: FunctionRegistry::with_builtins(),
        }
    }

    /// 设置字段值
    pub fn set_field(&mut self, name: &str, value: Value) {
        self.fields.insert(name.to_string(), value);
    }

    /// 设置限定字段值
    pub fn set_qualified_field(&mut self, table: &str, name: &str, value: Value) {
        self.fields.insert(format!("{}.{}", table, name), value);
    }

    /// 获取字段值
    pub fn get_field(&self, table: Option<&str>, name: &str) -> Result<Value, ExpressionError> {
        let key = if let Some(t) = table {
            format!("{}.{}", t, name)
        } else {
            name.to_string()
        };

        self.fields
            .get(&key)
            .cloned()
            .or_else(|| self.fields.get(name).cloned())
            .ok_or_else(|| ExpressionError::UnknownField(key))
    }

    /// 求值表达式
    pub fn evaluate(&self, expr: &Expression) -> Result<Value, ExpressionError> {
        match expr {
            Expression::Literal(v) => Ok(v.clone()),

            Expression::Field { table, name } => {
                self.get_field(table.as_deref(), name)
            }

            Expression::BinaryOp { op, left, right } => {
                let left_val = self.evaluate(left)?;
                let right_val = self.evaluate(right)?;
                self.evaluate_binary_op(*op, &left_val, &right_val)
            }

            Expression::UnaryOp { op, expr } => {
                let val = self.evaluate(expr)?;
                self.evaluate_unary_op(*op, &val)
            }

            Expression::Function { name, args } => {
                let arg_values: Result<Vec<Value>, _> =
                    args.iter().map(|a| self.evaluate(a)).collect();
                self.functions.call(name, &arg_values?)
            }

            Expression::If { condition, then_expr, else_expr } => {
                let cond = self.evaluate(condition)?;
                if cond.as_bool().unwrap_or(false) {
                    self.evaluate(then_expr)
                } else {
                    self.evaluate(else_expr)
                }
            }

            Expression::Case { cases, else_expr } => {
                for (cond, result) in cases {
                    let cond_val = self.evaluate(cond)?;
                    if cond_val.as_bool().unwrap_or(false) {
                        return self.evaluate(result);
                    }
                }
                if let Some(else_expr) = else_expr {
                    self.evaluate(else_expr)
                } else {
                    Ok(Value::Null)
                }
            }

            Expression::In { expr, list, negated } => {
                let val = self.evaluate(expr)?;
                let mut found = false;
                for item in list {
                    let item_val = self.evaluate(item)?;
                    if val == item_val {
                        found = true;
                        break;
                    }
                }
                Ok(Value::Boolean(if *negated { !found } else { found }))
            }

            Expression::Between { expr, low, high, negated } => {
                let val = self.evaluate(expr)?;
                let low_val = self.evaluate(low)?;
                let high_val = self.evaluate(high)?;

                let val_f = val.as_f64().ok_or(ExpressionError::TypeError(
                    "BETWEEN 需要数值类型".to_string(),
                ))?;
                let low_f = low_val.as_f64().ok_or(ExpressionError::TypeError(
                    "BETWEEN 需要数值类型".to_string(),
                ))?;
                let high_f = high_val.as_f64().ok_or(ExpressionError::TypeError(
                    "BETWEEN 需要数值类型".to_string(),
                ))?;

                let in_range = val_f >= low_f && val_f <= high_f;
                Ok(Value::Boolean(if *negated { !in_range } else { in_range }))
            }

            Expression::IsNull { expr, negated } => {
                let val = self.evaluate(expr)?;
                let is_null = val.is_null();
                Ok(Value::Boolean(if *negated { !is_null } else { is_null }))
            }

            Expression::Parenthesized(inner) => self.evaluate(inner),
        }
    }

    /// 计算二元运算
    fn evaluate_binary_op(
        &self,
        op: BinaryOperator,
        left: &Value,
        right: &Value,
    ) -> Result<Value, ExpressionError> {
        // NULL 传播
        if left.is_null() || right.is_null() {
            return match op {
                BinaryOperator::And => {
                    // NULL AND FALSE = FALSE
                    if let Value::Boolean(false) = left {
                        return Ok(Value::Boolean(false));
                    }
                    if let Value::Boolean(false) = right {
                        return Ok(Value::Boolean(false));
                    }
                    Ok(Value::Null)
                }
                BinaryOperator::Or => {
                    // NULL OR TRUE = TRUE
                    if let Value::Boolean(true) = left {
                        return Ok(Value::Boolean(true));
                    }
                    if let Value::Boolean(true) = right {
                        return Ok(Value::Boolean(true));
                    }
                    Ok(Value::Null)
                }
                _ => Ok(Value::Null),
            };
        }

        match op {
            // 算术运算
            BinaryOperator::Add => {
                let l = left.as_f64().ok_or(ExpressionError::TypeError("加法需要数值".to_string()))?;
                let r = right.as_f64().ok_or(ExpressionError::TypeError("加法需要数值".to_string()))?;
                Ok(Value::Float(l + r))
            }
            BinaryOperator::Subtract => {
                let l = left.as_f64().ok_or(ExpressionError::TypeError("减法需要数值".to_string()))?;
                let r = right.as_f64().ok_or(ExpressionError::TypeError("减法需要数值".to_string()))?;
                Ok(Value::Float(l - r))
            }
            BinaryOperator::Multiply => {
                let l = left.as_f64().ok_or(ExpressionError::TypeError("乘法需要数值".to_string()))?;
                let r = right.as_f64().ok_or(ExpressionError::TypeError("乘法需要数值".to_string()))?;
                Ok(Value::Float(l * r))
            }
            BinaryOperator::Divide => {
                let l = left.as_f64().ok_or(ExpressionError::TypeError("除法需要数值".to_string()))?;
                let r = right.as_f64().ok_or(ExpressionError::TypeError("除法需要数值".to_string()))?;
                if r == 0.0 {
                    return Err(ExpressionError::DivisionByZero);
                }
                Ok(Value::Float(l / r))
            }
            BinaryOperator::Modulo => {
                let l = left.as_i64().ok_or(ExpressionError::TypeError("取模需要整数".to_string()))?;
                let r = right.as_i64().ok_or(ExpressionError::TypeError("取模需要整数".to_string()))?;
                if r == 0 {
                    return Err(ExpressionError::DivisionByZero);
                }
                Ok(Value::Integer(l % r))
            }

            // 比较运算
            BinaryOperator::Equal => Ok(Value::Boolean(left == right)),
            BinaryOperator::NotEqual => Ok(Value::Boolean(left != right)),
            BinaryOperator::LessThan => {
                let l = left.as_f64().ok_or(ExpressionError::TypeError("比较需要数值".to_string()))?;
                let r = right.as_f64().ok_or(ExpressionError::TypeError("比较需要数值".to_string()))?;
                Ok(Value::Boolean(l < r))
            }
            BinaryOperator::LessThanOrEqual => {
                let l = left.as_f64().ok_or(ExpressionError::TypeError("比较需要数值".to_string()))?;
                let r = right.as_f64().ok_or(ExpressionError::TypeError("比较需要数值".to_string()))?;
                Ok(Value::Boolean(l <= r))
            }
            BinaryOperator::GreaterThan => {
                let l = left.as_f64().ok_or(ExpressionError::TypeError("比较需要数值".to_string()))?;
                let r = right.as_f64().ok_or(ExpressionError::TypeError("比较需要数值".to_string()))?;
                Ok(Value::Boolean(l > r))
            }
            BinaryOperator::GreaterThanOrEqual => {
                let l = left.as_f64().ok_or(ExpressionError::TypeError("比较需要数值".to_string()))?;
                let r = right.as_f64().ok_or(ExpressionError::TypeError("比较需要数值".to_string()))?;
                Ok(Value::Boolean(l >= r))
            }

            // 逻辑运算
            BinaryOperator::And => {
                let l = left.as_bool().ok_or(ExpressionError::TypeError("AND 需要布尔值".to_string()))?;
                let r = right.as_bool().ok_or(ExpressionError::TypeError("AND 需要布尔值".to_string()))?;
                Ok(Value::Boolean(l && r))
            }
            BinaryOperator::Or => {
                let l = left.as_bool().ok_or(ExpressionError::TypeError("OR 需要布尔值".to_string()))?;
                let r = right.as_bool().ok_or(ExpressionError::TypeError("OR 需要布尔值".to_string()))?;
                Ok(Value::Boolean(l || r))
            }

            // 字符串运算
            BinaryOperator::Concat => {
                Ok(Value::String(format!("{}{}", left.as_string(), right.as_string())))
            }
            BinaryOperator::Like => {
                let text = left.as_string();
                let pattern = right.as_string();
                // 简单的 LIKE 实现: % 匹配任意字符
                let regex_pattern = pattern
                    .replace('%', ".*")
                    .replace('_', ".");
                let re = regex::Regex::new(&format!("^{}$", regex_pattern))
                    .map_err(|e| ExpressionError::EvaluationError(e.to_string()))?;
                Ok(Value::Boolean(re.is_match(&text)))
            }
        }
    }

    /// 计算一元运算
    fn evaluate_unary_op(&self, op: UnaryOperator, val: &Value) -> Result<Value, ExpressionError> {
        if val.is_null() {
            return Ok(Value::Null);
        }

        match op {
            UnaryOperator::Negative => {
                let v = val.as_f64().ok_or(ExpressionError::TypeError("取负需要数值".to_string()))?;
                Ok(Value::Float(-v))
            }
            UnaryOperator::Not => {
                let v = val.as_bool().ok_or(ExpressionError::TypeError("NOT 需要布尔值".to_string()))?;
                Ok(Value::Boolean(!v))
            }
        }
    }
}

impl Default for EvaluationContext {
    fn default() -> Self {
        Self::new()
    }
}

/// 函数定义
type BuiltinFn = fn(&[Value]) -> Result<Value, ExpressionError>;

/// 函数注册表
pub struct FunctionRegistry {
    functions: HashMap<String, BuiltinFn>,
}

impl FunctionRegistry {
    /// 创建空的函数注册表
    pub fn new() -> Self {
        Self {
            functions: HashMap::new(),
        }
    }

    /// 创建包含内置函数的注册表
    pub fn with_builtins() -> Self {
        let mut registry = Self::new();

        // 数学函数
        registry.register("ABS", fn_abs);
        registry.register("ROUND", fn_round);
        registry.register("FLOOR", fn_floor);
        registry.register("CEIL", fn_ceil);
        registry.register("CEILING", fn_ceil);
        registry.register("SQRT", fn_sqrt);
        registry.register("POWER", fn_power);
        registry.register("POW", fn_power);
        registry.register("LOG", fn_log);
        registry.register("LOG10", fn_log10);
        registry.register("EXP", fn_exp);
        registry.register("MOD", fn_mod);
        registry.register("SIGN", fn_sign);

        // 字符串函数
        registry.register("UPPER", fn_upper);
        registry.register("LOWER", fn_lower);
        registry.register("LENGTH", fn_length);
        registry.register("LEN", fn_length);
        registry.register("TRIM", fn_trim);
        registry.register("LTRIM", fn_ltrim);
        registry.register("RTRIM", fn_rtrim);
        registry.register("LEFT", fn_left);
        registry.register("RIGHT", fn_right);
        registry.register("SUBSTRING", fn_substring);
        registry.register("SUBSTR", fn_substring);
        registry.register("REPLACE", fn_replace);
        registry.register("CONCAT", fn_concat);
        registry.register("CONCAT_WS", fn_concat_ws);
        registry.register("COALESCE", fn_coalesce);
        registry.register("NULLIF", fn_nullif);
        registry.register("IFNULL", fn_ifnull);

        // 日期函数
        registry.register("NOW", fn_now);
        registry.register("TODAY", fn_today);
        registry.register("YEAR", fn_year);
        registry.register("MONTH", fn_month);
        registry.register("DAY", fn_day);
        registry.register("HOUR", fn_hour);
        registry.register("MINUTE", fn_minute);
        registry.register("SECOND", fn_second);
        registry.register("DAYOFWEEK", fn_dayofweek);
        registry.register("DATEDIFF", fn_datediff);

        // 类型转换
        registry.register("CAST", fn_cast);
        registry.register("CONVERT", fn_cast);
        registry.register("TO_NUMBER", fn_to_number);
        registry.register("TO_STRING", fn_to_string);
        registry.register("TO_DATE", fn_to_date);

        registry
    }

    /// 注册函数
    pub fn register(&mut self, name: &str, func: BuiltinFn) {
        self.functions.insert(name.to_uppercase(), func);
    }

    /// 调用函数
    pub fn call(&self, name: &str, args: &[Value]) -> Result<Value, ExpressionError> {
        let func = self
            .functions
            .get(&name.to_uppercase())
            .ok_or_else(|| ExpressionError::UnknownFunction(name.to_string()))?;
        func(args)
    }
}

impl Default for FunctionRegistry {
    fn default() -> Self {
        Self::with_builtins()
    }
}

// ============ 内置函数实现 ============

fn fn_abs(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("ABS 需要 1 个参数".to_string()));
    }
    let v = args[0].as_f64().ok_or(ExpressionError::TypeError("ABS 需要数值".to_string()))?;
    Ok(Value::Float(v.abs()))
}

fn fn_round(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.is_empty() || args.len() > 2 {
        return Err(ExpressionError::ArgumentError("ROUND 需要 1-2 个参数".to_string()));
    }
    let v = args[0].as_f64().ok_or(ExpressionError::TypeError("ROUND 需要数值".to_string()))?;
    let decimals = if args.len() > 1 {
        args[1].as_i64().unwrap_or(0)
    } else {
        0
    };
    let factor = 10f64.powi(decimals as i32);
    Ok(Value::Float((v * factor).round() / factor))
}

fn fn_floor(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("FLOOR 需要 1 个参数".to_string()));
    }
    let v = args[0].as_f64().ok_or(ExpressionError::TypeError("FLOOR 需要数值".to_string()))?;
    Ok(Value::Float(v.floor()))
}

fn fn_ceil(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("CEIL 需要 1 个参数".to_string()));
    }
    let v = args[0].as_f64().ok_or(ExpressionError::TypeError("CEIL 需要数值".to_string()))?;
    Ok(Value::Float(v.ceil()))
}

fn fn_sqrt(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("SQRT 需要 1 个参数".to_string()));
    }
    let v = args[0].as_f64().ok_or(ExpressionError::TypeError("SQRT 需要数值".to_string()))?;
    if v < 0.0 {
        return Err(ExpressionError::EvaluationError("SQRT 的参数不能为负数".to_string()));
    }
    Ok(Value::Float(v.sqrt()))
}

fn fn_power(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 2 {
        return Err(ExpressionError::ArgumentError("POWER 需要 2 个参数".to_string()));
    }
    let base = args[0].as_f64().ok_or(ExpressionError::TypeError("POWER 需要数值".to_string()))?;
    let exp = args[1].as_f64().ok_or(ExpressionError::TypeError("POWER 需要数值".to_string()))?;
    Ok(Value::Float(base.powf(exp)))
}

fn fn_log(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("LOG 需要 1 个参数".to_string()));
    }
    let v = args[0].as_f64().ok_or(ExpressionError::TypeError("LOG 需要数值".to_string()))?;
    if v <= 0.0 {
        return Err(ExpressionError::EvaluationError("LOG 的参数必须为正数".to_string()));
    }
    Ok(Value::Float(v.ln()))
}

fn fn_log10(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("LOG10 需要 1 个参数".to_string()));
    }
    let v = args[0].as_f64().ok_or(ExpressionError::TypeError("LOG10 需要数值".to_string()))?;
    if v <= 0.0 {
        return Err(ExpressionError::EvaluationError("LOG10 的参数必须为正数".to_string()));
    }
    Ok(Value::Float(v.log10()))
}

fn fn_exp(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("EXP 需要 1 个参数".to_string()));
    }
    let v = args[0].as_f64().ok_or(ExpressionError::TypeError("EXP 需要数值".to_string()))?;
    Ok(Value::Float(v.exp()))
}

fn fn_mod(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 2 {
        return Err(ExpressionError::ArgumentError("MOD 需要 2 个参数".to_string()));
    }
    let a = args[0].as_i64().ok_or(ExpressionError::TypeError("MOD 需要整数".to_string()))?;
    let b = args[1].as_i64().ok_or(ExpressionError::TypeError("MOD 需要整数".to_string()))?;
    if b == 0 {
        return Err(ExpressionError::DivisionByZero);
    }
    Ok(Value::Integer(a % b))
}

fn fn_sign(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("SIGN 需要 1 个参数".to_string()));
    }
    let v = args[0].as_f64().ok_or(ExpressionError::TypeError("SIGN 需要数值".to_string()))?;
    Ok(Value::Integer(if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 }))
}

// 字符串函数
fn fn_upper(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("UPPER 需要 1 个参数".to_string()));
    }
    Ok(Value::String(args[0].as_string().to_uppercase()))
}

fn fn_lower(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("LOWER 需要 1 个参数".to_string()));
    }
    Ok(Value::String(args[0].as_string().to_lowercase()))
}

fn fn_length(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("LENGTH 需要 1 个参数".to_string()));
    }
    Ok(Value::Integer(args[0].as_string().len() as i64))
}

fn fn_trim(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("TRIM 需要 1 个参数".to_string()));
    }
    Ok(Value::String(args[0].as_string().trim().to_string()))
}

fn fn_ltrim(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("LTRIM 需要 1 个参数".to_string()));
    }
    Ok(Value::String(args[0].as_string().trim_start().to_string()))
}

fn fn_rtrim(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("RTRIM 需要 1 个参数".to_string()));
    }
    Ok(Value::String(args[0].as_string().trim_end().to_string()))
}

fn fn_left(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 2 {
        return Err(ExpressionError::ArgumentError("LEFT 需要 2 个参数".to_string()));
    }
    let s = args[0].as_string();
    let n = args[1].as_i64().ok_or(ExpressionError::TypeError("LEFT 第二个参数需要整数".to_string()))?;
    let n = n.max(0) as usize;
    Ok(Value::String(s.chars().take(n).collect()))
}

fn fn_right(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 2 {
        return Err(ExpressionError::ArgumentError("RIGHT 需要 2 个参数".to_string()));
    }
    let s = args[0].as_string();
    let n = args[1].as_i64().ok_or(ExpressionError::TypeError("RIGHT 第二个参数需要整数".to_string()))?;
    let n = n.max(0) as usize;
    let chars: Vec<char> = s.chars().collect();
    let start = chars.len().saturating_sub(n);
    Ok(Value::String(chars[start..].iter().collect()))
}

fn fn_substring(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() < 2 || args.len() > 3 {
        return Err(ExpressionError::ArgumentError("SUBSTRING 需要 2-3 个参数".to_string()));
    }
    let s = args[0].as_string();
    let start = args[1].as_i64().ok_or(ExpressionError::TypeError("SUBSTRING 第二个参数需要整数".to_string()))?;
    let start = (start.max(1) - 1) as usize; // SQL 的位置从 1 开始

    let chars: Vec<char> = s.chars().collect();
    if start >= chars.len() {
        return Ok(Value::String(String::new()));
    }

    let result = if args.len() == 3 {
        let len = args[2].as_i64().ok_or(ExpressionError::TypeError("SUBSTRING 第三个参数需要整数".to_string()))?;
        let len = len.max(0) as usize;
        chars[start..].iter().take(len).collect()
    } else {
        chars[start..].iter().collect()
    };

    Ok(Value::String(result))
}

fn fn_replace(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 3 {
        return Err(ExpressionError::ArgumentError("REPLACE 需要 3 个参数".to_string()));
    }
    let s = args[0].as_string();
    let from = args[1].as_string();
    let to = args[2].as_string();
    Ok(Value::String(s.replace(&from, &to)))
}

fn fn_concat(args: &[Value]) -> Result<Value, ExpressionError> {
    let result: String = args.iter().map(|v| v.as_string()).collect();
    Ok(Value::String(result))
}

fn fn_concat_ws(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.is_empty() {
        return Err(ExpressionError::ArgumentError("CONCAT_WS 需要至少 1 个参数".to_string()));
    }
    let separator = args[0].as_string();
    let result: String = args[1..]
        .iter()
        .filter(|v| !v.is_null())
        .map(|v| v.as_string())
        .collect::<Vec<_>>()
        .join(&separator);
    Ok(Value::String(result))
}

fn fn_coalesce(args: &[Value]) -> Result<Value, ExpressionError> {
    for arg in args {
        if !arg.is_null() {
            return Ok(arg.clone());
        }
    }
    Ok(Value::Null)
}

fn fn_nullif(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 2 {
        return Err(ExpressionError::ArgumentError("NULLIF 需要 2 个参数".to_string()));
    }
    if args[0] == args[1] {
        Ok(Value::Null)
    } else {
        Ok(args[0].clone())
    }
}

fn fn_ifnull(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 2 {
        return Err(ExpressionError::ArgumentError("IFNULL 需要 2 个参数".to_string()));
    }
    if args[0].is_null() {
        Ok(args[1].clone())
    } else {
        Ok(args[0].clone())
    }
}

// 日期函数
fn fn_now(_args: &[Value]) -> Result<Value, ExpressionError> {
    Ok(Value::DateTime(chrono::Utc::now().to_rfc3339()))
}

fn fn_today(_args: &[Value]) -> Result<Value, ExpressionError> {
    Ok(Value::Date(chrono::Utc::now().format("%Y-%m-%d").to_string()))
}

fn fn_year(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("YEAR 需要 1 个参数".to_string()));
    }
    let date_str = args[0].as_string();
    // 简单解析: 期望 YYYY-MM-DD 或 YYYY-MM-DDTHH:MM:SS 格式
    if date_str.len() >= 4 {
        if let Ok(year) = date_str[..4].parse::<i64>() {
            return Ok(Value::Integer(year));
        }
    }
    Err(ExpressionError::TypeError("无效的日期格式".to_string()))
}

fn fn_month(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("MONTH 需要 1 个参数".to_string()));
    }
    let date_str = args[0].as_string();
    if date_str.len() >= 7 {
        if let Ok(month) = date_str[5..7].parse::<i64>() {
            return Ok(Value::Integer(month));
        }
    }
    Err(ExpressionError::TypeError("无效的日期格式".to_string()))
}

fn fn_day(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("DAY 需要 1 个参数".to_string()));
    }
    let date_str = args[0].as_string();
    if date_str.len() >= 10 {
        if let Ok(day) = date_str[8..10].parse::<i64>() {
            return Ok(Value::Integer(day));
        }
    }
    Err(ExpressionError::TypeError("无效的日期格式".to_string()))
}

fn fn_hour(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("HOUR 需要 1 个参数".to_string()));
    }
    let datetime_str = args[0].as_string();
    // 期望格式包含时间部分
    if let Some(time_part) = datetime_str.split('T').nth(1).or_else(|| datetime_str.split(' ').nth(1)) {
        if time_part.len() >= 2 {
            if let Ok(hour) = time_part[..2].parse::<i64>() {
                return Ok(Value::Integer(hour));
            }
        }
    }
    Err(ExpressionError::TypeError("无效的时间格式".to_string()))
}

fn fn_minute(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("MINUTE 需要 1 个参数".to_string()));
    }
    let datetime_str = args[0].as_string();
    if let Some(time_part) = datetime_str.split('T').nth(1).or_else(|| datetime_str.split(' ').nth(1)) {
        if time_part.len() >= 5 {
            if let Ok(minute) = time_part[3..5].parse::<i64>() {
                return Ok(Value::Integer(minute));
            }
        }
    }
    Err(ExpressionError::TypeError("无效的时间格式".to_string()))
}

fn fn_second(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("SECOND 需要 1 个参数".to_string()));
    }
    let datetime_str = args[0].as_string();
    if let Some(time_part) = datetime_str.split('T').nth(1).or_else(|| datetime_str.split(' ').nth(1)) {
        if time_part.len() >= 8 {
            if let Ok(second) = time_part[6..8].parse::<i64>() {
                return Ok(Value::Integer(second));
            }
        }
    }
    Err(ExpressionError::TypeError("无效的时间格式".to_string()))
}

fn fn_dayofweek(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("DAYOFWEEK 需要 1 个参数".to_string()));
    }
    let date_str = args[0].as_string();
    if let Ok(date) = chrono::NaiveDate::parse_from_str(&date_str[..10.min(date_str.len())], "%Y-%m-%d") {
        use chrono::Datelike;
        return Ok(Value::Integer(date.weekday().num_days_from_sunday() as i64 + 1));
    }
    Err(ExpressionError::TypeError("无效的日期格式".to_string()))
}

fn fn_datediff(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 2 {
        return Err(ExpressionError::ArgumentError("DATEDIFF 需要 2 个参数".to_string()));
    }
    let date1_str = args[0].as_string();
    let date2_str = args[1].as_string();

    let date1 = chrono::NaiveDate::parse_from_str(&date1_str[..10.min(date1_str.len())], "%Y-%m-%d")
        .map_err(|_| ExpressionError::TypeError("无效的日期格式".to_string()))?;
    let date2 = chrono::NaiveDate::parse_from_str(&date2_str[..10.min(date2_str.len())], "%Y-%m-%d")
        .map_err(|_| ExpressionError::TypeError("无效的日期格式".to_string()))?;

    Ok(Value::Integer((date1 - date2).num_days()))
}

// 类型转换函数
fn fn_cast(args: &[Value]) -> Result<Value, ExpressionError> {
    // CAST(value, type) 简化版本
    if args.len() != 2 {
        return Err(ExpressionError::ArgumentError("CAST 需要 2 个参数".to_string()));
    }
    let target_type = args[1].as_string().to_uppercase();

    match target_type.as_str() {
        "INT" | "INTEGER" | "BIGINT" => {
            if let Some(v) = args[0].as_i64() {
                Ok(Value::Integer(v))
            } else {
                Err(ExpressionError::TypeError("无法转换为整数".to_string()))
            }
        }
        "FLOAT" | "DOUBLE" | "DECIMAL" | "NUMBER" => {
            if let Some(v) = args[0].as_f64() {
                Ok(Value::Float(v))
            } else {
                Err(ExpressionError::TypeError("无法转换为浮点数".to_string()))
            }
        }
        "STRING" | "VARCHAR" | "TEXT" => Ok(Value::String(args[0].as_string())),
        "BOOLEAN" | "BOOL" => {
            if let Some(v) = args[0].as_bool() {
                Ok(Value::Boolean(v))
            } else {
                Err(ExpressionError::TypeError("无法转换为布尔值".to_string()))
            }
        }
        _ => Err(ExpressionError::TypeError(format!("不支持的类型: {}", target_type))),
    }
}

fn fn_to_number(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("TO_NUMBER 需要 1 个参数".to_string()));
    }
    if let Some(v) = args[0].as_f64() {
        Ok(Value::Float(v))
    } else {
        Err(ExpressionError::TypeError("无法转换为数字".to_string()))
    }
}

fn fn_to_string(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("TO_STRING 需要 1 个参数".to_string()));
    }
    Ok(Value::String(args[0].as_string()))
}

fn fn_to_date(args: &[Value]) -> Result<Value, ExpressionError> {
    if args.len() != 1 {
        return Err(ExpressionError::ArgumentError("TO_DATE 需要 1 个参数".to_string()));
    }
    let s = args[0].as_string();
    // 尝试解析日期
    if chrono::NaiveDate::parse_from_str(&s[..10.min(s.len())], "%Y-%m-%d").is_ok() {
        Ok(Value::Date(s[..10.min(s.len())].to_string()))
    } else {
        Err(ExpressionError::TypeError("无法转换为日期".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_expression() {
        let mut parser = ExpressionParser::new("1 + 2");
        let expr = parser.parse().unwrap();

        let ctx = EvaluationContext::new();
        let result = ctx.evaluate(&expr).unwrap();
        assert_eq!(result, Value::Float(3.0));
    }

    #[test]
    fn test_parse_field_reference() {
        let mut parser = ExpressionParser::new("[Sales].[Amount]");
        let expr = parser.parse().unwrap();

        let mut ctx = EvaluationContext::new();
        ctx.set_qualified_field("Sales", "Amount", Value::Float(100.0));
        let result = ctx.evaluate(&expr).unwrap();
        assert_eq!(result, Value::Float(100.0));
    }

    #[test]
    fn test_function_call() {
        let mut parser = ExpressionParser::new("UPPER('hello')");
        let expr = parser.parse().unwrap();

        let ctx = EvaluationContext::new();
        let result = ctx.evaluate(&expr).unwrap();
        assert_eq!(result, Value::String("HELLO".to_string()));
    }

    #[test]
    fn test_if_expression() {
        let mut parser = ExpressionParser::new("IF(x > 10, 'high', 'low')");
        let expr = parser.parse().unwrap();

        let mut ctx = EvaluationContext::new();
        ctx.set_field("x", Value::Integer(15));
        let result = ctx.evaluate(&expr).unwrap();
        assert_eq!(result, Value::String("high".to_string()));
    }

    #[test]
    fn test_case_expression() {
        let mut parser = ExpressionParser::new("CASE WHEN x = 1 THEN 'one' WHEN x = 2 THEN 'two' ELSE 'other' END");
        let expr = parser.parse().unwrap();

        let mut ctx = EvaluationContext::new();
        ctx.set_field("x", Value::Integer(2));
        let result = ctx.evaluate(&expr).unwrap();
        assert_eq!(result, Value::String("two".to_string()));
    }

    #[test]
    fn test_complex_expression() {
        let mut parser = ExpressionParser::new("(price * quantity) - discount");
        let expr = parser.parse().unwrap();

        let mut ctx = EvaluationContext::new();
        ctx.set_field("price", Value::Float(10.0));
        ctx.set_field("quantity", Value::Integer(5));
        ctx.set_field("discount", Value::Float(5.0));
        let result = ctx.evaluate(&expr).unwrap();
        assert_eq!(result, Value::Float(45.0));
    }
}
