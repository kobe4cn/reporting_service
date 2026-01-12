//! 表达式解析器
//!
//! 解析和验证计算字段表达式

use std::collections::HashSet;

/// 表达式解析错误
#[derive(Debug, thiserror::Error)]
pub enum ExpressionError {
    #[error("语法错误: {message} at position {position}")]
    SyntaxError { message: String, position: usize },
    #[error("未知字段: {0}")]
    UnknownField(String),
    #[error("类型不匹配: expected {expected}, found {found}")]
    TypeMismatch { expected: String, found: String },
    #[error("不支持的函数: {0}")]
    UnsupportedFunction(String),
    #[error("参数数量错误: {function} expects {expected} arguments, got {got}")]
    WrongArgumentCount {
        function: String,
        expected: usize,
        got: usize,
    },
}

/// Token 类型
#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // 字面量
    Number(f64),
    String(String),
    Boolean(bool),
    Null,

    // 标识符
    Identifier(String),

    // 运算符
    Plus,
    Minus,
    Multiply,
    Divide,
    Modulo,
    Power,

    // 比较运算符
    Equal,
    NotEqual,
    LessThan,
    LessEqual,
    GreaterThan,
    GreaterEqual,

    // 逻辑运算符
    And,
    Or,
    Not,

    // 括号
    LeftParen,
    RightParen,

    // 分隔符
    Comma,

    // 关键字
    Case,
    When,
    Then,
    Else,
    End,
    As,

    // 聚合函数
    Sum,
    Avg,
    Count,
    Min,
    Max,
    CountDistinct,

    // 窗口函数关键字
    Over,
    PartitionBy,
    OrderBy,
    Rows,
    Range,
    Between,
    Unbounded,
    Preceding,
    Following,
    Current,
    Row,
    Lag,
    Lead,

    // 其他
    Eof,
}

/// Token
#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub position: usize,
}

/// 表达式解析结果
#[derive(Debug)]
pub struct ParseResult {
    pub valid: bool,
    pub inferred_type: Option<DataType>,
    pub referenced_fields: HashSet<String>,
    pub error: Option<ExpressionError>,
}

/// 数据类型
#[derive(Debug, Clone, PartialEq)]
pub enum DataType {
    String,
    Number,
    Boolean,
    Date,
    DateTime,
    Unknown,
}

/// 表达式解析器
pub struct ExpressionParser {
    available_fields: HashSet<String>,
}

impl ExpressionParser {
    /// 创建表达式解析器
    pub fn new(available_fields: HashSet<String>) -> Self {
        Self { available_fields }
    }

    /// 解析表达式
    pub fn parse(&self, expression: &str) -> ParseResult {
        let mut referenced_fields = HashSet::new();

        // 词法分析
        let tokens = match self.tokenize(expression) {
            Ok(t) => t,
            Err(e) => {
                return ParseResult {
                    valid: false,
                    inferred_type: None,
                    referenced_fields,
                    error: Some(e),
                }
            }
        };

        // 提取字段引用
        for token in &tokens {
            if let TokenType::Identifier(name) = &token.token_type {
                // 检查是否是已知函数
                let known_functions = [
                    "sum", "avg", "count", "min", "max", "abs", "round", "floor", "ceil",
                    "concat", "lower", "upper", "trim", "substring", "length",
                    "date", "year", "month", "day", "hour", "minute", "second",
                    "if", "coalesce", "nullif",
                ];

                if !known_functions.contains(&name.to_lowercase().as_str()) {
                    referenced_fields.insert(name.clone());
                }
            }
        }

        // 验证字段存在
        for field in referenced_fields.iter() {
            if !self.available_fields.contains(field) {
                let field_name = field.clone();
                return ParseResult {
                    valid: false,
                    inferred_type: None,
                    referenced_fields,
                    error: Some(ExpressionError::UnknownField(field_name)),
                };
            }
        }

        // 简化的语法验证
        if let Err(e) = self.validate_syntax(&tokens) {
            return ParseResult {
                valid: false,
                inferred_type: None,
                referenced_fields,
                error: Some(e),
            };
        }

        // 类型推断 (简化版)
        let inferred_type = self.infer_type(&tokens);

        ParseResult {
            valid: true,
            inferred_type: Some(inferred_type),
            referenced_fields,
            error: None,
        }
    }

    /// 词法分析
    fn tokenize(&self, expression: &str) -> Result<Vec<Token>, ExpressionError> {
        let mut tokens = Vec::new();
        let chars: Vec<char> = expression.chars().collect();
        let mut pos = 0;

        while pos < chars.len() {
            let c = chars[pos];

            // 跳过空白
            if c.is_whitespace() {
                pos += 1;
                continue;
            }

            let start_pos = pos;

            // 数字
            if c.is_ascii_digit() || (c == '.' && pos + 1 < chars.len() && chars[pos + 1].is_ascii_digit()) {
                let mut num_str = String::new();
                while pos < chars.len() && (chars[pos].is_ascii_digit() || chars[pos] == '.') {
                    num_str.push(chars[pos]);
                    pos += 1;
                }
                let num: f64 = num_str.parse().map_err(|_| ExpressionError::SyntaxError {
                    message: "Invalid number".to_string(),
                    position: start_pos,
                })?;
                tokens.push(Token {
                    token_type: TokenType::Number(num),
                    position: start_pos,
                });
                continue;
            }

            // 字符串字面量
            if c == '\'' || c == '"' {
                let quote = c;
                pos += 1;
                let mut string = String::new();
                while pos < chars.len() && chars[pos] != quote {
                    string.push(chars[pos]);
                    pos += 1;
                }
                if pos >= chars.len() {
                    return Err(ExpressionError::SyntaxError {
                        message: "Unterminated string".to_string(),
                        position: start_pos,
                    });
                }
                pos += 1; // skip closing quote
                tokens.push(Token {
                    token_type: TokenType::String(string),
                    position: start_pos,
                });
                continue;
            }

            // 标识符和关键字
            if c.is_alphabetic() || c == '_' {
                let mut ident = String::new();
                while pos < chars.len() && (chars[pos].is_alphanumeric() || chars[pos] == '_') {
                    ident.push(chars[pos]);
                    pos += 1;
                }

                let token_type = match ident.to_uppercase().as_str() {
                    "AND" => TokenType::And,
                    "OR" => TokenType::Or,
                    "NOT" => TokenType::Not,
                    "CASE" => TokenType::Case,
                    "WHEN" => TokenType::When,
                    "THEN" => TokenType::Then,
                    "ELSE" => TokenType::Else,
                    "END" => TokenType::End,
                    "AS" => TokenType::As,
                    "SUM" => TokenType::Sum,
                    "AVG" => TokenType::Avg,
                    "COUNT" => TokenType::Count,
                    "MIN" => TokenType::Min,
                    "MAX" => TokenType::Max,
                    "TRUE" => TokenType::Boolean(true),
                    "FALSE" => TokenType::Boolean(false),
                    "NULL" => TokenType::Null,
                    "OVER" => TokenType::Over,
                    "PARTITION" => TokenType::PartitionBy,
                    "ORDER" => TokenType::OrderBy,
                    "LAG" => TokenType::Lag,
                    "LEAD" => TokenType::Lead,
                    _ => TokenType::Identifier(ident),
                };

                tokens.push(Token {
                    token_type,
                    position: start_pos,
                });
                continue;
            }

            // 运算符
            let token_type = match c {
                '+' => TokenType::Plus,
                '-' => TokenType::Minus,
                '*' => TokenType::Multiply,
                '/' => TokenType::Divide,
                '%' => TokenType::Modulo,
                '^' => TokenType::Power,
                '(' => TokenType::LeftParen,
                ')' => TokenType::RightParen,
                ',' => TokenType::Comma,
                '=' => {
                    if pos + 1 < chars.len() && chars[pos + 1] == '=' {
                        pos += 1;
                    }
                    TokenType::Equal
                }
                '<' => {
                    if pos + 1 < chars.len() && chars[pos + 1] == '=' {
                        pos += 1;
                        TokenType::LessEqual
                    } else if pos + 1 < chars.len() && chars[pos + 1] == '>' {
                        pos += 1;
                        TokenType::NotEqual
                    } else {
                        TokenType::LessThan
                    }
                }
                '>' => {
                    if pos + 1 < chars.len() && chars[pos + 1] == '=' {
                        pos += 1;
                        TokenType::GreaterEqual
                    } else {
                        TokenType::GreaterThan
                    }
                }
                '!' => {
                    if pos + 1 < chars.len() && chars[pos + 1] == '=' {
                        pos += 1;
                        TokenType::NotEqual
                    } else {
                        TokenType::Not
                    }
                }
                _ => {
                    return Err(ExpressionError::SyntaxError {
                        message: format!("Unexpected character: {}", c),
                        position: pos,
                    });
                }
            };

            tokens.push(Token {
                token_type,
                position: start_pos,
            });
            pos += 1;
        }

        tokens.push(Token {
            token_type: TokenType::Eof,
            position: chars.len(),
        });

        Ok(tokens)
    }

    /// 验证语法
    fn validate_syntax(&self, tokens: &[Token]) -> Result<(), ExpressionError> {
        // 检查括号平衡
        let mut paren_count = 0;
        for token in tokens {
            match token.token_type {
                TokenType::LeftParen => paren_count += 1,
                TokenType::RightParen => {
                    paren_count -= 1;
                    if paren_count < 0 {
                        return Err(ExpressionError::SyntaxError {
                            message: "Unmatched closing parenthesis".to_string(),
                            position: token.position,
                        });
                    }
                }
                _ => {}
            }
        }

        if paren_count != 0 {
            return Err(ExpressionError::SyntaxError {
                message: "Unmatched opening parenthesis".to_string(),
                position: tokens.last().map(|t| t.position).unwrap_or(0),
            });
        }

        Ok(())
    }

    /// 类型推断
    fn infer_type(&self, tokens: &[Token]) -> DataType {
        // 简化的类型推断
        for token in tokens {
            match &token.token_type {
                TokenType::String(_) => return DataType::String,
                TokenType::Boolean(_) => return DataType::Boolean,
                TokenType::Sum | TokenType::Avg | TokenType::Count | TokenType::Min | TokenType::Max => {
                    return DataType::Number;
                }
                _ => {}
            }
        }

        DataType::Number
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_expression() {
        let fields: HashSet<String> = ["revenue", "cost"].iter().map(|s| s.to_string()).collect();
        let parser = ExpressionParser::new(fields);

        let result = parser.parse("revenue - cost");
        assert!(result.valid);
        assert!(result.referenced_fields.contains("revenue"));
        assert!(result.referenced_fields.contains("cost"));
    }

    #[test]
    fn test_function_expression() {
        let fields: HashSet<String> = ["amount"].iter().map(|s| s.to_string()).collect();
        let parser = ExpressionParser::new(fields);

        let result = parser.parse("SUM(amount) * 100");
        assert!(result.valid);
        assert!(result.referenced_fields.contains("amount"));
    }

    #[test]
    fn test_unknown_field() {
        let fields: HashSet<String> = HashSet::new();
        let parser = ExpressionParser::new(fields);

        let result = parser.parse("unknown_field + 1");
        assert!(!result.valid);
        assert!(matches!(result.error, Some(ExpressionError::UnknownField(_))));
    }

    #[test]
    fn test_unbalanced_parentheses() {
        let fields: HashSet<String> = ["a"].iter().map(|s| s.to_string()).collect();
        let parser = ExpressionParser::new(fields);

        let result = parser.parse("(a + 1");
        assert!(!result.valid);
    }
}
