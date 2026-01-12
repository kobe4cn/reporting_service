//! 自定义断言宏
//!
//! 提供领域特定的断言宏

/// 断言 JSON 响应成功
#[macro_export]
macro_rules! assert_api_success {
    ($response:expr) => {{
        let resp = &$response;
        assert!(
            resp.is_success(),
            "Expected successful response, got status {}",
            resp.status
        );
    }};
    ($response:expr, $status:expr) => {{
        let resp = &$response;
        assert_eq!(
            resp.status, $status,
            "Expected status {}, got {}",
            $status, resp.status
        );
    }};
}

/// 断言 JSON 响应包含字段
#[macro_export]
macro_rules! assert_json_contains {
    ($response:expr, $($key:expr => $value:expr),+ $(,)?) => {{
        let json: serde_json::Value = $response.json().expect("Failed to parse JSON");
        $(
            let key = $key;
            let expected = serde_json::json!($value);
            let actual = json.get(key).expect(&format!("Key '{}' not found in response", key));
            assert_eq!(
                actual, &expected,
                "Expected {} = {:?}, got {:?}",
                key, expected, actual
            );
        )+
    }};
}

/// 断言 JSON 数组长度
#[macro_export]
macro_rules! assert_json_array_len {
    ($response:expr, $field:expr, $len:expr) => {{
        let json: serde_json::Value = $response.json().expect("Failed to parse JSON");
        let arr = json
            .get($field)
            .expect(&format!("Field '{}' not found", $field))
            .as_array()
            .expect(&format!("Field '{}' is not an array", $field));
        assert_eq!(
            arr.len(),
            $len,
            "Expected array length {}, got {}",
            $len,
            arr.len()
        );
    }};
    ($response:expr, $len:expr) => {{
        let json: serde_json::Value = $response.json().expect("Failed to parse JSON");
        let arr = json.as_array().expect("Response is not an array");
        assert_eq!(
            arr.len(),
            $len,
            "Expected array length {}, got {}",
            $len,
            arr.len()
        );
    }};
}

/// 断言错误响应
#[macro_export]
macro_rules! assert_api_error {
    ($response:expr, $status:expr) => {{
        let resp = &$response;
        assert_eq!(
            resp.status, $status,
            "Expected error status {}, got {}",
            $status, resp.status
        );
    }};
    ($response:expr, $status:expr, $message:expr) => {{
        let resp = &$response;
        assert_eq!(
            resp.status, $status,
            "Expected error status {}, got {}",
            $status, resp.status
        );
        let body = resp.text();
        assert!(
            body.contains($message),
            "Expected error message containing '{}', got '{}'",
            $message,
            body
        );
    }};
}

/// 断言响应时间在允许范围内
#[macro_export]
macro_rules! assert_response_time {
    ($duration:expr, $max_ms:expr) => {{
        let duration_ms = $duration.as_millis();
        assert!(
            duration_ms <= $max_ms,
            "Response time {}ms exceeded maximum {}ms",
            duration_ms,
            $max_ms
        );
    }};
}

/// 断言两个浮点数近似相等
#[macro_export]
macro_rules! assert_float_eq {
    ($left:expr, $right:expr) => {{
        let epsilon = 1e-6;
        let left = $left as f64;
        let right = $right as f64;
        assert!(
            (left - right).abs() < epsilon,
            "Expected {} to equal {} (epsilon: {})",
            left,
            right,
            epsilon
        );
    }};
    ($left:expr, $right:expr, $epsilon:expr) => {{
        let left = $left as f64;
        let right = $right as f64;
        let epsilon = $epsilon as f64;
        assert!(
            (left - right).abs() < epsilon,
            "Expected {} to equal {} (epsilon: {})",
            left,
            right,
            epsilon
        );
    }};
}

/// 断言集合包含元素
#[macro_export]
macro_rules! assert_contains {
    ($collection:expr, $item:expr) => {{
        let collection = &$collection;
        let item = &$item;
        assert!(
            collection.contains(item),
            "Expected collection to contain {:?}",
            item
        );
    }};
}

/// 断言集合不包含元素
#[macro_export]
macro_rules! assert_not_contains {
    ($collection:expr, $item:expr) => {{
        let collection = &$collection;
        let item = &$item;
        assert!(
            !collection.contains(item),
            "Expected collection not to contain {:?}",
            item
        );
    }};
}

/// 断言 Option 是 Some 并返回值
#[macro_export]
macro_rules! assert_some {
    ($option:expr) => {{
        match $option {
            Some(v) => v,
            None => panic!("Expected Some, got None"),
        }
    }};
    ($option:expr, $expected:expr) => {{
        match $option {
            Some(v) => {
                assert_eq!(v, $expected, "Some value mismatch");
                v
            }
            None => panic!("Expected Some({:?}), got None", $expected),
        }
    }};
}

/// 断言 Option 是 None
#[macro_export]
macro_rules! assert_none {
    ($option:expr) => {{
        if let Some(v) = $option {
            panic!("Expected None, got Some({:?})", v);
        }
    }};
}

/// 断言 Result 是 Ok 并返回值
#[macro_export]
macro_rules! assert_ok {
    ($result:expr) => {{
        match $result {
            Ok(v) => v,
            Err(e) => panic!("Expected Ok, got Err({:?})", e),
        }
    }};
}

/// 断言 Result 是 Err
#[macro_export]
macro_rules! assert_err {
    ($result:expr) => {{
        match $result {
            Ok(v) => panic!("Expected Err, got Ok({:?})", v),
            Err(e) => e,
        }
    }};
}

/// 断言字符串匹配正则表达式
#[macro_export]
macro_rules! assert_matches_regex {
    ($text:expr, $pattern:expr) => {{
        let re = regex::Regex::new($pattern).expect("Invalid regex pattern");
        assert!(
            re.is_match($text),
            "Expected '{}' to match pattern '{}'",
            $text,
            $pattern
        );
    }};
}

/// 断言 UUID 格式有效
#[macro_export]
macro_rules! assert_valid_uuid {
    ($value:expr) => {{
        uuid::Uuid::parse_str($value).expect(&format!("Invalid UUID format: {}", $value))
    }};
}

/// 断言时间戳在合理范围内
#[macro_export]
macro_rules! assert_recent_timestamp {
    ($timestamp:expr) => {{
        let now = chrono::Utc::now();
        let ts = $timestamp;
        let diff = (now - ts).num_seconds().abs();
        assert!(
            diff < 60,
            "Expected timestamp to be within 60 seconds of now, diff: {}s",
            diff
        );
    }};
    ($timestamp:expr, $max_seconds:expr) => {{
        let now = chrono::Utc::now();
        let ts = $timestamp;
        let diff = (now - ts).num_seconds().abs();
        assert!(
            diff < $max_seconds,
            "Expected timestamp to be within {}s of now, diff: {}s",
            $max_seconds,
            diff
        );
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assert_float_eq() {
        assert_float_eq!(1.0, 1.0);
        assert_float_eq!(1.0, 1.0000001);
        assert_float_eq!(1.0, 1.1, 0.2);
    }

    #[test]
    fn test_assert_some_none() {
        let some_value: Option<i32> = Some(42);
        let result = assert_some!(some_value);
        assert_eq!(result, 42);

        let none_value: Option<i32> = None;
        assert_none!(none_value);
    }

    #[test]
    fn test_assert_ok_err() {
        let ok_result: Result<i32, &str> = Ok(42);
        let value = assert_ok!(ok_result);
        assert_eq!(value, 42);

        let err_result: Result<i32, &str> = Err("error");
        let error = assert_err!(err_result);
        assert_eq!(error, "error");
    }

    #[test]
    fn test_assert_contains() {
        let vec = vec![1, 2, 3, 4, 5];
        assert_contains!(vec, 3);
        assert_not_contains!(vec, 6);
    }

    #[test]
    fn test_assert_valid_uuid() {
        let uuid = "550e8400-e29b-41d4-a716-446655440000";
        assert_valid_uuid!(uuid);
    }
}
