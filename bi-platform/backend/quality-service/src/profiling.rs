//! 数据剖析模块
//!
//! 提供数据统计分析、模式发现和分布检测

use crate::models::*;
use std::collections::HashMap;
use thiserror::Error;

/// 剖析错误
#[derive(Debug, Error)]
pub enum ProfilingError {
    #[error("数据源错误: {0}")]
    DataSourceError(String),

    #[error("剖析失败: {0}")]
    ProfilingFailed(String),

    #[error("列不存在: {0}")]
    ColumnNotFound(String),

    #[error("不支持的数据类型: {0}")]
    UnsupportedType(String),
}

/// 数据剖析器
pub struct DataProfiler {
    config: ProfilerConfig,
}

/// 剖析器配置
#[derive(Debug, Clone)]
pub struct ProfilerConfig {
    pub max_sample_size: i64,
    pub max_distinct_values: i32,
    pub max_pattern_count: i32,
    pub bucket_count: i32,
}

impl Default for ProfilerConfig {
    fn default() -> Self {
        Self {
            max_sample_size: 100_000,
            max_distinct_values: 1000,
            max_pattern_count: 20,
            bucket_count: 10,
        }
    }
}

impl DataProfiler {
    pub fn new() -> Self {
        Self {
            config: ProfilerConfig::default(),
        }
    }

    pub fn with_config(config: ProfilerConfig) -> Self {
        Self { config }
    }

    /// 剖析表数据
    pub fn profile_table(
        &self,
        datasource_id: &str,
        table_name: &str,
        data: &[serde_json::Value],
        columns: Option<&[String]>,
    ) -> Result<TableProfile, ProfilingError> {
        let start = std::time::Instant::now();

        if data.is_empty() {
            let profile_id = uuid::Uuid::new_v4().to_string();
            return Ok(TableProfile {
                id: profile_id.clone(),
                profile_id,
                tenant_id: String::new(), // 由调用者设置
                datasource_id: datasource_id.to_string(),
                table_name: table_name.to_string(),
                row_count: 0,
                column_count: 0,
                size_bytes: None,
                columns: vec![],
                profiled_at: chrono::Utc::now(),
                profiling_time_ms: start.elapsed().as_millis() as i64,
            });
        }

        // 获取列列表
        let column_names: Vec<String> = if let Some(cols) = columns {
            cols.to_vec()
        } else {
            self.discover_columns(data)
        };

        // 剖析每列
        let mut column_profiles = Vec::new();
        for col_name in &column_names {
            let col_profile = self.profile_column(col_name, data)?;
            column_profiles.push(col_profile);
        }

        let profile_id = uuid::Uuid::new_v4().to_string();
        Ok(TableProfile {
            id: profile_id.clone(),
            profile_id,
            tenant_id: String::new(), // 由调用者设置
            datasource_id: datasource_id.to_string(),
            table_name: table_name.to_string(),
            row_count: data.len() as i64,
            column_count: column_names.len() as i32,
            size_bytes: None,
            columns: column_profiles,
            profiled_at: chrono::Utc::now(),
            profiling_time_ms: start.elapsed().as_millis() as i64,
        })
    }

    /// 发现列
    fn discover_columns(&self, data: &[serde_json::Value]) -> Vec<String> {
        let mut columns = Vec::new();
        if let Some(first) = data.first() {
            if let Some(obj) = first.as_object() {
                columns.extend(obj.keys().cloned());
            }
        }
        columns
    }

    /// 剖析单列
    pub fn profile_column(
        &self,
        column_name: &str,
        data: &[serde_json::Value],
    ) -> Result<ColumnProfile, ProfilingError> {
        let values: Vec<&serde_json::Value> = data
            .iter()
            .map(|row| row.get(column_name).unwrap_or(&serde_json::Value::Null))
            .collect();

        let data_type = self.infer_data_type(&values);
        let nullable = values.iter().any(|v| v.is_null());
        let stats = self.compute_stats(column_name, &values, &data_type);
        let patterns = self.analyze_patterns(&values);
        let distribution = self.compute_distribution(&values, &data_type);

        Ok(ColumnProfile {
            column_name: column_name.to_string(),
            data_type,
            nullable,
            stats: Some(stats),
            patterns: Some(patterns),
            distribution: Some(distribution),
        })
    }

    /// 推断数据类型
    fn infer_data_type(&self, values: &[&serde_json::Value]) -> String {
        let mut type_counts: HashMap<&str, i32> = HashMap::new();

        for value in values {
            let type_name = match value {
                serde_json::Value::Null => "null",
                serde_json::Value::Bool(_) => "boolean",
                serde_json::Value::Number(n) => {
                    if n.is_i64() {
                        "integer"
                    } else {
                        "float"
                    }
                }
                serde_json::Value::String(_) => "string",
                serde_json::Value::Array(_) => "array",
                serde_json::Value::Object(_) => "object",
            };
            *type_counts.entry(type_name).or_insert(0) += 1;
        }

        // 返回最常见的非空类型
        type_counts.remove("null");
        type_counts
            .into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(t, _)| t.to_string())
            .unwrap_or_else(|| "unknown".to_string())
    }

    /// 计算统计信息
    fn compute_stats(
        &self,
        _column_name: &str,
        values: &[&serde_json::Value],
        data_type: &str,
    ) -> ColumnStats {
        let total_count = values.len() as i64;
        let null_count = values.iter().filter(|v| v.is_null()).count() as i64;
        let null_percentage = if total_count > 0 {
            (null_count as f64 / total_count as f64) * 100.0
        } else {
            0.0
        };

        // 计算唯一值
        let mut distinct_values: Vec<String> = values
            .iter()
            .filter(|v| !v.is_null())
            .map(|v| v.to_string())
            .collect();
        distinct_values.sort();
        distinct_values.dedup();
        let distinct_count = distinct_values.len() as i64;
        let uniqueness = if total_count - null_count > 0 {
            (distinct_count as f64 / (total_count - null_count) as f64) * 100.0
        } else {
            0.0
        };

        // 数值统计
        let (min_val, max_val, avg_val, sum_val, std_dev) = if data_type == "integer" || data_type == "float" {
            self.compute_numeric_stats(values)
        } else {
            (None, None, None, None, None)
        };

        // 字符串长度统计
        let (min_len, max_len, avg_len) = if data_type == "string" {
            self.compute_string_length_stats(values)
        } else {
            (None, None, None)
        };

        ColumnStats {
            total_count,
            null_count,
            null_percentage,
            distinct_count,
            uniqueness,
            min_value: min_val,
            max_value: max_val,
            avg_value: avg_val,
            sum_value: sum_val,
            std_dev,
            min_length: min_len,
            max_length: max_len,
            avg_length: avg_len,
        }
    }

    /// 计算数值统计
    fn compute_numeric_stats(
        &self,
        values: &[&serde_json::Value],
    ) -> (
        Option<serde_json::Value>,
        Option<serde_json::Value>,
        Option<f64>,
        Option<f64>,
        Option<f64>,
    ) {
        let numbers: Vec<f64> = values
            .iter()
            .filter_map(|v| match v {
                serde_json::Value::Number(n) => n.as_f64(),
                _ => None,
            })
            .collect();

        if numbers.is_empty() {
            return (None, None, None, None, None);
        }

        let min = numbers.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = numbers.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let sum: f64 = numbers.iter().sum();
        let avg = sum / numbers.len() as f64;

        // 计算标准差
        let variance: f64 = numbers.iter().map(|x| (x - avg).powi(2)).sum::<f64>() / numbers.len() as f64;
        let std_dev = variance.sqrt();

        (
            Some(serde_json::json!(min)),
            Some(serde_json::json!(max)),
            Some(avg),
            Some(sum),
            Some(std_dev),
        )
    }

    /// 计算字符串长度统计
    fn compute_string_length_stats(
        &self,
        values: &[&serde_json::Value],
    ) -> (Option<i32>, Option<i32>, Option<f64>) {
        let lengths: Vec<i32> = values
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.len() as i32))
            .collect();

        if lengths.is_empty() {
            return (None, None, None);
        }

        let min = *lengths.iter().min().unwrap();
        let max = *lengths.iter().max().unwrap();
        let avg = lengths.iter().sum::<i32>() as f64 / lengths.len() as f64;

        (Some(min), Some(max), Some(avg))
    }

    /// 分析模式
    fn analyze_patterns(&self, values: &[&serde_json::Value]) -> PatternAnalysis {
        let strings: Vec<&str> = values.iter().filter_map(|v| v.as_str()).collect();

        if strings.is_empty() {
            return PatternAnalysis {
                patterns: vec![],
                suggested_regex: None,
                is_email: false,
                is_phone: false,
                is_url: false,
                is_date: false,
                is_numeric_string: false,
            };
        }

        // 检测常见模式
        let is_email = self.check_email_pattern(&strings);
        let is_phone = self.check_phone_pattern(&strings);
        let is_url = self.check_url_pattern(&strings);
        let is_date = self.check_date_pattern(&strings);
        let is_numeric_string = self.check_numeric_string_pattern(&strings);

        // 提取模式
        let patterns = self.extract_patterns(&strings);

        // 生成建议的正则表达式
        let suggested_regex = if is_email {
            Some(r"^[\w.-]+@[\w.-]+\.\w+$".to_string())
        } else if is_phone {
            Some(r"^[+\d][\d\s-]{8,}$".to_string())
        } else if is_url {
            Some(r"^https?://[\w.-]+".to_string())
        } else {
            None
        };

        PatternAnalysis {
            patterns,
            suggested_regex,
            is_email,
            is_phone,
            is_url,
            is_date,
            is_numeric_string,
        }
    }

    fn check_email_pattern(&self, strings: &[&str]) -> bool {
        if strings.is_empty() {
            return false;
        }
        let email_re = regex::Regex::new(r"^[\w.-]+@[\w.-]+\.\w+$").unwrap();
        let match_count = strings.iter().filter(|s| email_re.is_match(s)).count();
        match_count as f64 / strings.len() as f64 > 0.8
    }

    fn check_phone_pattern(&self, strings: &[&str]) -> bool {
        if strings.is_empty() {
            return false;
        }
        let phone_re = regex::Regex::new(r"^[+\d][\d\s-]{8,}$").unwrap();
        let match_count = strings.iter().filter(|s| phone_re.is_match(s)).count();
        match_count as f64 / strings.len() as f64 > 0.8
    }

    fn check_url_pattern(&self, strings: &[&str]) -> bool {
        if strings.is_empty() {
            return false;
        }
        let url_re = regex::Regex::new(r"^https?://").unwrap();
        let match_count = strings.iter().filter(|s| url_re.is_match(s)).count();
        match_count as f64 / strings.len() as f64 > 0.8
    }

    fn check_date_pattern(&self, strings: &[&str]) -> bool {
        if strings.is_empty() {
            return false;
        }
        let date_re = regex::Regex::new(r"^\d{4}-\d{2}-\d{2}").unwrap();
        let match_count = strings.iter().filter(|s| date_re.is_match(s)).count();
        match_count as f64 / strings.len() as f64 > 0.8
    }

    fn check_numeric_string_pattern(&self, strings: &[&str]) -> bool {
        if strings.is_empty() {
            return false;
        }
        let match_count = strings.iter().filter(|s| s.parse::<f64>().is_ok()).count();
        match_count as f64 / strings.len() as f64 > 0.8
    }

    fn extract_patterns(&self, strings: &[&str]) -> Vec<PatternInfo> {
        // 将字符串转换为模式（用 A 表示字母，9 表示数字，其他保持不变）
        let mut pattern_counts: HashMap<String, (i64, Vec<String>)> = HashMap::new();

        for s in strings {
            let pattern = self.to_pattern(s);
            let entry = pattern_counts.entry(pattern).or_insert((0, Vec::new()));
            entry.0 += 1;
            if entry.1.len() < 3 {
                entry.1.push(s.to_string());
            }
        }

        let total = strings.len() as f64;
        let mut patterns: Vec<PatternInfo> = pattern_counts
            .into_iter()
            .map(|(pattern, (count, examples))| PatternInfo {
                pattern,
                count,
                percentage: (count as f64 / total) * 100.0,
                examples,
            })
            .collect();

        patterns.sort_by(|a, b| b.count.cmp(&a.count));
        patterns.truncate(self.config.max_pattern_count as usize);
        patterns
    }

    fn to_pattern(&self, s: &str) -> String {
        s.chars()
            .map(|c| {
                if c.is_ascii_alphabetic() {
                    'A'
                } else if c.is_ascii_digit() {
                    '9'
                } else {
                    c
                }
            })
            .collect()
    }

    /// 计算分布
    fn compute_distribution(
        &self,
        values: &[&serde_json::Value],
        data_type: &str,
    ) -> Distribution {
        match data_type {
            "integer" | "float" => self.compute_numeric_distribution(values),
            "string" | "boolean" => self.compute_categorical_distribution(values),
            _ => Distribution {
                distribution_type: DistributionType::Categorical,
                buckets: vec![],
                percentiles: None,
            },
        }
    }

    fn compute_numeric_distribution(&self, values: &[&serde_json::Value]) -> Distribution {
        let numbers: Vec<f64> = values
            .iter()
            .filter_map(|v| match v {
                serde_json::Value::Number(n) => n.as_f64(),
                _ => None,
            })
            .collect();

        if numbers.is_empty() {
            return Distribution {
                distribution_type: DistributionType::Numeric,
                buckets: vec![],
                percentiles: None,
            };
        }

        let mut sorted = numbers.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let min = sorted.first().unwrap();
        let max = sorted.last().unwrap();
        let range = max - min;

        // 计算百分位数
        let percentiles = Percentiles {
            p1: self.percentile(&sorted, 1.0),
            p5: self.percentile(&sorted, 5.0),
            p10: self.percentile(&sorted, 10.0),
            p25: self.percentile(&sorted, 25.0),
            p50: self.percentile(&sorted, 50.0),
            p75: self.percentile(&sorted, 75.0),
            p90: self.percentile(&sorted, 90.0),
            p95: self.percentile(&sorted, 95.0),
            p99: self.percentile(&sorted, 99.0),
        };

        // 创建直方图
        let bucket_count = self.config.bucket_count;
        let bucket_size = if range > 0.0 {
            range / bucket_count as f64
        } else {
            1.0
        };

        let mut buckets = Vec::new();
        let total = numbers.len() as f64;

        for i in 0..bucket_count {
            let lower = min + (i as f64 * bucket_size);
            let upper = if i == bucket_count - 1 {
                *max + 0.001 // 包含最大值
            } else {
                min + ((i + 1) as f64 * bucket_size)
            };

            let count = numbers
                .iter()
                .filter(|&&n| n >= lower && n < upper)
                .count() as i64;

            buckets.push(DistributionBucket {
                label: format!("{:.2} - {:.2}", lower, upper),
                lower_bound: Some(lower),
                upper_bound: Some(upper),
                count,
                percentage: (count as f64 / total) * 100.0,
            });
        }

        Distribution {
            distribution_type: DistributionType::Numeric,
            buckets,
            percentiles: Some(percentiles),
        }
    }

    fn percentile(&self, sorted: &[f64], p: f64) -> f64 {
        if sorted.is_empty() {
            return 0.0;
        }
        let idx = ((p / 100.0) * (sorted.len() - 1) as f64).round() as usize;
        sorted[idx.min(sorted.len() - 1)]
    }

    fn compute_categorical_distribution(&self, values: &[&serde_json::Value]) -> Distribution {
        let mut value_counts: HashMap<String, i64> = HashMap::new();

        for value in values {
            if !value.is_null() {
                let key = value.to_string();
                *value_counts.entry(key).or_insert(0) += 1;
            }
        }

        let total = values.iter().filter(|v| !v.is_null()).count() as f64;
        let mut buckets: Vec<DistributionBucket> = value_counts
            .into_iter()
            .map(|(label, count)| DistributionBucket {
                label,
                lower_bound: None,
                upper_bound: None,
                count,
                percentage: if total > 0.0 {
                    (count as f64 / total) * 100.0
                } else {
                    0.0
                },
            })
            .collect();

        buckets.sort_by(|a, b| b.count.cmp(&a.count));
        buckets.truncate(self.config.max_distinct_values as usize);

        Distribution {
            distribution_type: DistributionType::Categorical,
            buckets,
            percentiles: None,
        }
    }
}

impl Default for DataProfiler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_data() -> Vec<serde_json::Value> {
        vec![
            serde_json::json!({"name": "Alice", "age": 25, "email": "alice@example.com", "status": "active"}),
            serde_json::json!({"name": "Bob", "age": 30, "email": "bob@example.com", "status": "active"}),
            serde_json::json!({"name": "Charlie", "age": 35, "email": "charlie@example.com", "status": "inactive"}),
            serde_json::json!({"name": "Diana", "age": 28, "email": "diana@example.com", "status": "active"}),
            serde_json::json!({"name": null, "age": null, "email": null, "status": null}),
        ]
    }

    #[test]
    fn test_profile_table() {
        let profiler = DataProfiler::new();
        let data = create_test_data();

        let profile = profiler
            .profile_table("ds-1", "users", &data, None)
            .unwrap();

        assert_eq!(profile.row_count, 5);
        assert_eq!(profile.column_count, 4);
        assert_eq!(profile.columns.len(), 4);
    }

    #[test]
    fn test_profile_numeric_column() {
        let profiler = DataProfiler::new();
        let data = create_test_data();

        let profile = profiler.profile_column("age", &data).unwrap();

        assert_eq!(profile.column_name, "age");
        assert_eq!(profile.data_type, "integer");
        assert!(profile.nullable);

        let stats = profile.stats.unwrap();
        assert_eq!(stats.total_count, 5);
        assert_eq!(stats.null_count, 1);
    }

    #[test]
    fn test_profile_string_column() {
        let profiler = DataProfiler::new();
        let data = create_test_data();

        let profile = profiler.profile_column("name", &data).unwrap();

        assert_eq!(profile.data_type, "string");

        let stats = profile.stats.unwrap();
        assert_eq!(stats.distinct_count, 4);
    }

    #[test]
    fn test_email_pattern_detection() {
        let profiler = DataProfiler::new();
        let data = create_test_data();

        let profile = profiler.profile_column("email", &data).unwrap();
        let patterns = profile.patterns.unwrap();

        assert!(patterns.is_email);
    }

    #[test]
    fn test_numeric_distribution() {
        let profiler = DataProfiler::new();
        let data = create_test_data();

        let profile = profiler.profile_column("age", &data).unwrap();
        let distribution = profile.distribution.unwrap();

        assert_eq!(distribution.distribution_type, DistributionType::Numeric);
        assert!(distribution.percentiles.is_some());
    }

    #[test]
    fn test_categorical_distribution() {
        let profiler = DataProfiler::new();
        let data = create_test_data();

        let profile = profiler.profile_column("status", &data).unwrap();
        let distribution = profile.distribution.unwrap();

        assert_eq!(distribution.distribution_type, DistributionType::Categorical);
        assert!(distribution.buckets.len() <= 2); // active and inactive
    }
}
