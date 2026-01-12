//! 通用工具函数

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// 生成 UUID v7（时间有序）
pub fn generate_id() -> String {
    Uuid::now_v7().to_string()
}

/// 生成 UUID v4（随机）
pub fn generate_random_id() -> String {
    Uuid::new_v4().to_string()
}

/// 获取当前 UTC 时间
pub fn now() -> DateTime<Utc> {
    Utc::now()
}

/// 时间戳转换为 DateTime
pub fn from_timestamp(timestamp: i64) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp(timestamp, 0)
}

/// 安全截断字符串
pub fn truncate_string(s: &str, max_len: usize) -> &str {
    if s.len() <= max_len {
        s
    } else {
        let mut end = max_len;
        while !s.is_char_boundary(end) && end > 0 {
            end -= 1;
        }
        &s[..end]
    }
}

/// 将 snake_case 转换为 camelCase
pub fn snake_to_camel(s: &str) -> String {
    let mut result = String::new();
    let mut capitalize_next = false;

    for c in s.chars() {
        if c == '_' {
            capitalize_next = true;
        } else if capitalize_next {
            result.push(c.to_ascii_uppercase());
            capitalize_next = false;
        } else {
            result.push(c);
        }
    }

    result
}

/// 将 camelCase 转换为 snake_case
pub fn camel_to_snake(s: &str) -> String {
    let mut result = String::new();

    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                result.push('_');
            }
            result.push(c.to_ascii_lowercase());
        } else {
            result.push(c);
        }
    }

    result
}

/// 掩码敏感信息
pub fn mask_sensitive(s: &str, visible_start: usize, visible_end: usize) -> String {
    let len = s.len();
    if len <= visible_start + visible_end {
        return "*".repeat(len);
    }

    let start = &s[..visible_start];
    let end = &s[len - visible_end..];
    let mask = "*".repeat(len - visible_start - visible_end);

    format!("{}{}{}", start, mask, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_id() {
        let id1 = generate_id();
        let id2 = generate_id();
        assert_ne!(id1, id2);
        assert_eq!(id1.len(), 36);
    }

    #[test]
    fn test_truncate_string() {
        assert_eq!(truncate_string("hello", 10), "hello");
        assert_eq!(truncate_string("hello world", 5), "hello");
    }

    #[test]
    fn test_snake_to_camel() {
        assert_eq!(snake_to_camel("hello_world"), "helloWorld");
        assert_eq!(snake_to_camel("user_id"), "userId");
    }

    #[test]
    fn test_camel_to_snake() {
        assert_eq!(camel_to_snake("helloWorld"), "hello_world");
        assert_eq!(camel_to_snake("userId"), "user_id");
    }

    #[test]
    fn test_mask_sensitive() {
        assert_eq!(mask_sensitive("1234567890", 2, 2), "12******90");
        assert_eq!(mask_sensitive("abc", 1, 1), "a*c");
    }
}
