//! # Benchmark Management
//!
//! 基准测试定义、执行和结果分析模块。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

use crate::models::{
    BenchmarkComparison, BenchmarkConfig, BenchmarkDefinition, BenchmarkResult, BenchmarkStatus,
    BenchmarkType,
};

// ============================================================================
// Errors
// ============================================================================

/// 基准测试错误
#[derive(Debug, Error)]
pub enum BenchmarkError {
    #[error("Benchmark not found: {0}")]
    NotFound(String),

    #[error("Benchmark already running: {0}")]
    AlreadyRunning(String),

    #[error("Invalid benchmark configuration: {0}")]
    InvalidConfig(String),

    #[error("Execution error: {0}")]
    ExecutionError(String),

    #[error("Result not found: {0}")]
    ResultNotFound(String),
}

// ============================================================================
// Benchmark Runner
// ============================================================================

/// 基准测试运行器 trait
#[async_trait]
pub trait BenchmarkRunner: Send + Sync {
    /// 运行基准测试
    async fn run(&self, benchmark: &BenchmarkDefinition) -> Result<BenchmarkResult, BenchmarkError>;

    /// 取消正在运行的基准测试
    async fn cancel(&self, benchmark_id: &str) -> Result<(), BenchmarkError>;

    /// 获取运行状态
    async fn get_status(&self, benchmark_id: &str) -> Option<BenchmarkStatus>;
}

/// 默认基准测试运行器
pub struct DefaultBenchmarkRunner {
    running: Arc<RwLock<HashMap<String, BenchmarkStatus>>>,
}

impl DefaultBenchmarkRunner {
    pub fn new() -> Self {
        Self {
            running: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for DefaultBenchmarkRunner {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl BenchmarkRunner for DefaultBenchmarkRunner {
    async fn run(&self, benchmark: &BenchmarkDefinition) -> Result<BenchmarkResult, BenchmarkError> {
        // 检查是否已在运行
        {
            let running = self.running.read().await;
            if let Some(status) = running.get(&benchmark.id) {
                if *status == BenchmarkStatus::Running {
                    return Err(BenchmarkError::AlreadyRunning(benchmark.id.clone()));
                }
            }
        }

        // 设置为运行状态
        {
            let mut running = self.running.write().await;
            running.insert(benchmark.id.clone(), BenchmarkStatus::Running);
        }

        let started_at = Utc::now();

        // 执行基准测试（简化实现）
        let result = self.execute_benchmark(benchmark, started_at).await;

        // 更新状态
        {
            let mut running = self.running.write().await;
            running.insert(
                benchmark.id.clone(),
                if result.is_ok() {
                    BenchmarkStatus::Completed
                } else {
                    BenchmarkStatus::Failed
                },
            );
        }

        result
    }

    async fn cancel(&self, benchmark_id: &str) -> Result<(), BenchmarkError> {
        let mut running = self.running.write().await;
        if let Some(status) = running.get_mut(benchmark_id) {
            *status = BenchmarkStatus::Cancelled;
            Ok(())
        } else {
            Err(BenchmarkError::NotFound(benchmark_id.to_string()))
        }
    }

    async fn get_status(&self, benchmark_id: &str) -> Option<BenchmarkStatus> {
        let running = self.running.read().await;
        running.get(benchmark_id).copied()
    }
}

impl DefaultBenchmarkRunner {
    async fn execute_benchmark(
        &self,
        benchmark: &BenchmarkDefinition,
        started_at: DateTime<Utc>,
    ) -> Result<BenchmarkResult, BenchmarkError> {
        let config = &benchmark.config;
        let total_requests = config.test_iterations as i64 * config.concurrent_users as i64;

        // 模拟基准测试执行
        // 实际实现中会执行真实的查询和测量
        let mut latencies: Vec<i64> = Vec::new();
        for _ in 0..config.test_iterations {
            // 模拟随机延迟 10-100ms
            let latency = 10 + (rand_simple() * 90.0) as i64;
            latencies.push(latency);
        }

        latencies.sort();
        let total_duration: i64 = latencies.iter().sum();
        let avg_latency = total_duration as f64 / latencies.len() as f64;

        let completed_at = Utc::now();
        let duration_ms = (completed_at - started_at).num_milliseconds();

        Ok(BenchmarkResult {
            id: uuid::Uuid::new_v4().to_string(),
            benchmark_id: benchmark.id.clone(),
            benchmark_name: benchmark.name.clone(),
            tenant_id: benchmark.tenant_id.clone(),
            status: BenchmarkStatus::Completed,
            started_at,
            completed_at: Some(completed_at),
            total_requests,
            successful_requests: total_requests,
            failed_requests: 0,
            total_duration_ms: duration_ms,
            avg_latency_ms: avg_latency,
            min_latency_ms: *latencies.first().unwrap_or(&0),
            max_latency_ms: *latencies.last().unwrap_or(&0),
            p50_latency_ms: percentile(&latencies, 50.0),
            p90_latency_ms: percentile(&latencies, 90.0),
            p99_latency_ms: percentile(&latencies, 99.0),
            throughput_rps: if duration_ms > 0 {
                (total_requests as f64 / duration_ms as f64) * 1000.0
            } else {
                0.0
            },
            error_rate: 0.0,
            detailed_results: None,
        })
    }
}

// 简单的伪随机数生成（用于测试）
fn rand_simple() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    (nanos % 1000) as f64 / 1000.0
}

fn percentile(sorted_values: &[i64], p: f64) -> f64 {
    if sorted_values.is_empty() {
        return 0.0;
    }
    let index = (p / 100.0 * (sorted_values.len() - 1) as f64).round() as usize;
    sorted_values.get(index).copied().unwrap_or(0) as f64
}

// ============================================================================
// Benchmark Manager
// ============================================================================

/// 基准测试管理器
pub struct BenchmarkManager {
    definitions: Arc<RwLock<HashMap<String, BenchmarkDefinition>>>,
    results: Arc<RwLock<HashMap<String, BenchmarkResult>>>,
    runner: Arc<dyn BenchmarkRunner>,
}

impl BenchmarkManager {
    pub fn new(runner: Arc<dyn BenchmarkRunner>) -> Self {
        Self {
            definitions: Arc::new(RwLock::new(HashMap::new())),
            results: Arc::new(RwLock::new(HashMap::new())),
            runner,
        }
    }

    pub fn with_default_runner() -> Self {
        Self::new(Arc::new(DefaultBenchmarkRunner::new()))
    }

    // ========================================================================
    // Definition Management
    // ========================================================================

    /// 创建基准测试定义
    pub async fn create_benchmark(
        &self,
        definition: BenchmarkDefinition,
    ) -> Result<BenchmarkDefinition, BenchmarkError> {
        self.validate_config(&definition.config)?;

        let mut definitions = self.definitions.write().await;
        if definitions.contains_key(&definition.id) {
            return Err(BenchmarkError::InvalidConfig(format!(
                "Benchmark already exists: {}",
                definition.id
            )));
        }
        definitions.insert(definition.id.clone(), definition.clone());
        Ok(definition)
    }

    /// 获取基准测试定义
    pub async fn get_benchmark(&self, id: &str) -> Result<Option<BenchmarkDefinition>, BenchmarkError> {
        let definitions = self.definitions.read().await;
        Ok(definitions.get(id).cloned())
    }

    /// 列出租户的基准测试
    pub async fn list_benchmarks(
        &self,
        tenant_id: &str,
    ) -> Result<Vec<BenchmarkDefinition>, BenchmarkError> {
        let definitions = self.definitions.read().await;
        let result: Vec<_> = definitions
            .values()
            .filter(|d| d.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    /// 更新基准测试定义
    pub async fn update_benchmark(
        &self,
        definition: BenchmarkDefinition,
    ) -> Result<BenchmarkDefinition, BenchmarkError> {
        self.validate_config(&definition.config)?;

        let mut definitions = self.definitions.write().await;
        if !definitions.contains_key(&definition.id) {
            return Err(BenchmarkError::NotFound(definition.id));
        }
        definitions.insert(definition.id.clone(), definition.clone());
        Ok(definition)
    }

    /// 删除基准测试定义
    pub async fn delete_benchmark(&self, id: &str) -> Result<bool, BenchmarkError> {
        let mut definitions = self.definitions.write().await;
        Ok(definitions.remove(id).is_some())
    }

    // ========================================================================
    // Execution
    // ========================================================================

    /// 运行基准测试
    pub async fn run_benchmark(&self, id: &str) -> Result<BenchmarkResult, BenchmarkError> {
        let definitions = self.definitions.read().await;
        let definition = definitions
            .get(id)
            .ok_or_else(|| BenchmarkError::NotFound(id.to_string()))?
            .clone();
        drop(definitions);

        let result = self.runner.run(&definition).await?;

        // 保存结果
        let mut results = self.results.write().await;
        results.insert(result.id.clone(), result.clone());

        Ok(result)
    }

    /// 取消基准测试
    pub async fn cancel_benchmark(&self, id: &str) -> Result<(), BenchmarkError> {
        self.runner.cancel(id).await
    }

    /// 获取运行状态
    pub async fn get_status(&self, id: &str) -> Option<BenchmarkStatus> {
        self.runner.get_status(id).await
    }

    // ========================================================================
    // Results
    // ========================================================================

    /// 获取基准测试结果
    pub async fn get_result(&self, id: &str) -> Result<Option<BenchmarkResult>, BenchmarkError> {
        let results = self.results.read().await;
        Ok(results.get(id).cloned())
    }

    /// 列出基准测试结果
    pub async fn list_results(
        &self,
        benchmark_id: &str,
    ) -> Result<Vec<BenchmarkResult>, BenchmarkError> {
        let results = self.results.read().await;
        let result: Vec<_> = results
            .values()
            .filter(|r| r.benchmark_id == benchmark_id)
            .cloned()
            .collect();
        Ok(result)
    }

    /// 获取最新结果
    pub async fn get_latest_result(
        &self,
        benchmark_id: &str,
    ) -> Result<Option<BenchmarkResult>, BenchmarkError> {
        let results = self.results.read().await;
        let latest = results
            .values()
            .filter(|r| r.benchmark_id == benchmark_id && r.status == BenchmarkStatus::Completed)
            .max_by_key(|r| r.completed_at)
            .cloned();
        Ok(latest)
    }

    /// 比较两次基准测试结果
    pub async fn compare_results(
        &self,
        baseline_id: &str,
        compare_id: &str,
    ) -> Result<BenchmarkComparison, BenchmarkError> {
        let results = self.results.read().await;

        let baseline = results
            .get(baseline_id)
            .ok_or_else(|| BenchmarkError::ResultNotFound(baseline_id.to_string()))?;
        let compare = results
            .get(compare_id)
            .ok_or_else(|| BenchmarkError::ResultNotFound(compare_id.to_string()))?;

        let latency_change = if baseline.avg_latency_ms > 0.0 {
            ((compare.avg_latency_ms - baseline.avg_latency_ms) / baseline.avg_latency_ms) * 100.0
        } else {
            0.0
        };

        let throughput_change = if baseline.throughput_rps > 0.0 {
            ((compare.throughput_rps - baseline.throughput_rps) / baseline.throughput_rps) * 100.0
        } else {
            0.0
        };

        let error_rate_change = compare.error_rate - baseline.error_rate;

        // 检测回归：延迟增加超过 10% 或吞吐量下降超过 10%
        let regression_detected = latency_change > 10.0 || throughput_change < -10.0;

        let mut improvements = Vec::new();
        let mut regressions = Vec::new();

        if latency_change < -5.0 {
            improvements.push(format!(
                "Latency improved by {:.1}%",
                latency_change.abs()
            ));
        } else if latency_change > 5.0 {
            regressions.push(format!("Latency increased by {:.1}%", latency_change));
        }

        if throughput_change > 5.0 {
            improvements.push(format!("Throughput improved by {:.1}%", throughput_change));
        } else if throughput_change < -5.0 {
            regressions.push(format!(
                "Throughput decreased by {:.1}%",
                throughput_change.abs()
            ));
        }

        if error_rate_change < -1.0 {
            improvements.push(format!(
                "Error rate improved by {:.1}%",
                error_rate_change.abs()
            ));
        } else if error_rate_change > 1.0 {
            regressions.push(format!(
                "Error rate increased by {:.1}%",
                error_rate_change
            ));
        }

        Ok(BenchmarkComparison {
            baseline_result_id: baseline_id.to_string(),
            compare_result_id: compare_id.to_string(),
            latency_change_percent: latency_change,
            throughput_change_percent: throughput_change,
            error_rate_change_percent: error_rate_change,
            regression_detected,
            improvements,
            regressions,
            compared_at: Utc::now(),
        })
    }

    // ========================================================================
    // Validation
    // ========================================================================

    fn validate_config(&self, config: &BenchmarkConfig) -> Result<(), BenchmarkError> {
        if config.test_iterations <= 0 {
            return Err(BenchmarkError::InvalidConfig(
                "test_iterations must be positive".to_string(),
            ));
        }
        if config.concurrent_users <= 0 {
            return Err(BenchmarkError::InvalidConfig(
                "concurrent_users must be positive".to_string(),
            ));
        }
        if config.duration_seconds <= 0 {
            return Err(BenchmarkError::InvalidConfig(
                "duration_seconds must be positive".to_string(),
            ));
        }
        if config.timeout_ms <= 0 {
            return Err(BenchmarkError::InvalidConfig(
                "timeout_ms must be positive".to_string(),
            ));
        }
        Ok(())
    }
}

impl Default for BenchmarkManager {
    fn default() -> Self {
        Self::with_default_runner()
    }
}

// ============================================================================
// Benchmark Templates
// ============================================================================

/// 基准测试模板
pub struct BenchmarkTemplates;

impl BenchmarkTemplates {
    /// 创建查询性能基准测试模板
    pub fn query_performance(tenant_id: &str, queries: Vec<String>) -> BenchmarkDefinition {
        BenchmarkDefinition {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Query Performance Benchmark".to_string(),
            description: Some("Standard query performance benchmark".to_string()),
            tenant_id: tenant_id.to_string(),
            benchmark_type: BenchmarkType::QueryPerformance,
            config: BenchmarkConfig {
                warmup_iterations: 10,
                test_iterations: 100,
                concurrent_users: 1,
                ramp_up_seconds: 0,
                duration_seconds: 60,
                target_queries: queries,
                target_datasources: Vec::new(),
                think_time_ms: 0,
                timeout_ms: 30000,
            },
            schedule: None,
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// 创建并发负载基准测试模板
    pub fn concurrent_load(
        tenant_id: &str,
        concurrent_users: i32,
        duration_seconds: i32,
    ) -> BenchmarkDefinition {
        BenchmarkDefinition {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Concurrent Load Benchmark".to_string(),
            description: Some("Test system behavior under concurrent load".to_string()),
            tenant_id: tenant_id.to_string(),
            benchmark_type: BenchmarkType::ConcurrentLoad,
            config: BenchmarkConfig {
                warmup_iterations: 5,
                test_iterations: 50,
                concurrent_users,
                ramp_up_seconds: 30,
                duration_seconds,
                target_queries: Vec::new(),
                target_datasources: Vec::new(),
                think_time_ms: 100,
                timeout_ms: 60000,
            },
            schedule: None,
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// 创建压力测试模板
    pub fn stress_test(tenant_id: &str, max_users: i32) -> BenchmarkDefinition {
        BenchmarkDefinition {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Stress Test".to_string(),
            description: Some("Find system breaking point".to_string()),
            tenant_id: tenant_id.to_string(),
            benchmark_type: BenchmarkType::Stress,
            config: BenchmarkConfig {
                warmup_iterations: 0,
                test_iterations: 100,
                concurrent_users: max_users,
                ramp_up_seconds: 60,
                duration_seconds: 300,
                target_queries: Vec::new(),
                target_datasources: Vec::new(),
                think_time_ms: 50,
                timeout_ms: 120000,
            },
            schedule: None,
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_benchmark() -> BenchmarkDefinition {
        BenchmarkDefinition {
            id: "bench-1".to_string(),
            name: "Test Benchmark".to_string(),
            description: None,
            tenant_id: "tenant-1".to_string(),
            benchmark_type: BenchmarkType::QueryPerformance,
            config: BenchmarkConfig {
                warmup_iterations: 5,
                test_iterations: 10,
                concurrent_users: 1,
                ramp_up_seconds: 0,
                duration_seconds: 60,
                target_queries: vec!["SELECT 1".to_string()],
                target_datasources: vec!["ds-1".to_string()],
                think_time_ms: 0,
                timeout_ms: 30000,
            },
            schedule: None,
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[tokio::test]
    async fn test_benchmark_manager_create() {
        let manager = BenchmarkManager::with_default_runner();
        let benchmark = create_test_benchmark();

        let created = manager.create_benchmark(benchmark.clone()).await.unwrap();
        assert_eq!(created.id, "bench-1");

        let fetched = manager.get_benchmark("bench-1").await.unwrap().unwrap();
        assert_eq!(fetched.name, "Test Benchmark");
    }

    #[tokio::test]
    async fn test_benchmark_manager_run() {
        let manager = BenchmarkManager::with_default_runner();
        let benchmark = create_test_benchmark();
        manager.create_benchmark(benchmark).await.unwrap();

        let result = manager.run_benchmark("bench-1").await.unwrap();
        assert_eq!(result.status, BenchmarkStatus::Completed);
        assert!(result.avg_latency_ms > 0.0);
    }

    #[tokio::test]
    async fn test_benchmark_comparison() {
        let manager = BenchmarkManager::with_default_runner();
        let benchmark = create_test_benchmark();
        manager.create_benchmark(benchmark).await.unwrap();

        // Run benchmark twice
        let result1 = manager.run_benchmark("bench-1").await.unwrap();
        let result2 = manager.run_benchmark("bench-1").await.unwrap();

        let comparison = manager
            .compare_results(&result1.id, &result2.id)
            .await
            .unwrap();

        // Results should be similar for the same benchmark
        assert!(comparison.latency_change_percent.abs() < 100.0);
    }

    #[test]
    fn test_benchmark_templates() {
        let query_bench = BenchmarkTemplates::query_performance(
            "tenant-1",
            vec!["SELECT * FROM users".to_string()],
        );
        assert_eq!(query_bench.benchmark_type, BenchmarkType::QueryPerformance);

        let load_bench = BenchmarkTemplates::concurrent_load("tenant-1", 10, 120);
        assert_eq!(load_bench.benchmark_type, BenchmarkType::ConcurrentLoad);
        assert_eq!(load_bench.config.concurrent_users, 10);

        let stress_bench = BenchmarkTemplates::stress_test("tenant-1", 100);
        assert_eq!(stress_bench.benchmark_type, BenchmarkType::Stress);
    }
}
