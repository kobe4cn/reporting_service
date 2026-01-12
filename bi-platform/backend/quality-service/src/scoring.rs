//! 质量评分模块
//!
//! 提供多维度数据质量评分计算

use crate::models::*;
use std::collections::HashMap;
use thiserror::Error;

/// 评分错误
#[derive(Debug, Error)]
pub enum ScoringError {
    #[error("配置无效: {0}")]
    InvalidConfig(String),

    #[error("计算失败: {0}")]
    CalculationError(String),

    #[error("数据不足: {0}")]
    InsufficientData(String),
}

/// 质量评分器
pub struct QualityScorer {
    config: ScoringConfig,
}

impl QualityScorer {
    pub fn new(config: ScoringConfig) -> Self {
        Self { config }
    }

    /// 使用默认权重创建评分器
    pub fn with_default_weights(tenant_id: &str) -> Self {
        Self {
            config: ScoringConfig {
                id: uuid::Uuid::new_v4().to_string(),
                tenant_id: tenant_id.to_string(),
                name: "Default Scoring".to_string(),
                dimensions: vec![
                    DimensionWeight { dimension: QualityDimension::Completeness, weight: 0.2 },
                    DimensionWeight { dimension: QualityDimension::Uniqueness, weight: 0.15 },
                    DimensionWeight { dimension: QualityDimension::Validity, weight: 0.2 },
                    DimensionWeight { dimension: QualityDimension::Consistency, weight: 0.15 },
                    DimensionWeight { dimension: QualityDimension::Timeliness, weight: 0.15 },
                    DimensionWeight { dimension: QualityDimension::Accuracy, weight: 0.15 },
                ],
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            },
        }
    }

    /// 计算质量评分
    pub fn calculate_score(
        &self,
        target_id: &str,
        target_type: ScoreTargetType,
        execution_results: &[RuleExecutionResult],
        rules: &[QualityRule],
        previous_score: Option<&QualityScore>,
    ) -> Result<QualityScore, ScoringError> {
        if execution_results.is_empty() {
            return Err(ScoringError::InsufficientData(
                "No execution results provided".to_string(),
            ));
        }

        // 按维度分组规则执行结果
        let mut dimension_results: HashMap<QualityDimension, Vec<(&RuleExecutionResult, &QualityRule)>> =
            HashMap::new();

        for result in execution_results {
            if let Some(rule) = rules.iter().find(|r| r.id == result.rule_id) {
                let dimension = self.rule_type_to_dimension(&rule.rule_type);
                dimension_results
                    .entry(dimension)
                    .or_default()
                    .push((result, rule));
            }
        }

        // 计算各维度评分
        let mut dimension_scores: HashMap<QualityDimension, DimensionScore> = HashMap::new();
        let mut total_weighted_score = 0.0;
        let mut total_weight = 0.0;

        for dim_weight in &self.config.dimensions {
            let dim = dim_weight.dimension;
            let weight = dim_weight.weight;

            let (score, rule_count, passed_rules, details) =
                if let Some(results) = dimension_results.get(&dim) {
                    self.calculate_dimension_score(results)
                } else {
                    (100.0, 0, 0, vec![]) // 无规则时默认满分
                };

            let weighted_score = score * weight;
            total_weighted_score += weighted_score;
            total_weight += weight;

            dimension_scores.insert(
                dim,
                DimensionScore {
                    score,
                    weight,
                    weighted_score,
                    rule_count,
                    passed_rules,
                    details,
                },
            );
        }

        // 计算总体评分（归一化）
        let overall_score = if total_weight > 0.0 {
            total_weighted_score / total_weight
        } else {
            0.0
        };

        // 计算趋势
        let trend = self.calculate_trend(overall_score, previous_score);

        let now = chrono::Utc::now();
        let score_id = uuid::Uuid::new_v4().to_string();
        Ok(QualityScore {
            id: score_id.clone(),
            score_id,
            tenant_id: String::new(), // 由调用者设置
            target_id: target_id.to_string(),
            target_type,
            overall_score,
            grade: QualityGrade::from_score(overall_score),
            dimension_scores,
            trend,
            computed_at: now,
            calculated_at: now,
        })
    }

    /// 规则类型映射到质量维度
    fn rule_type_to_dimension(&self, rule_type: &RuleType) -> QualityDimension {
        match rule_type {
            RuleType::Completeness => QualityDimension::Completeness,
            RuleType::Uniqueness => QualityDimension::Uniqueness,
            RuleType::Validity => QualityDimension::Validity,
            RuleType::Consistency => QualityDimension::Consistency,
            RuleType::Timeliness => QualityDimension::Timeliness,
            RuleType::Accuracy => QualityDimension::Accuracy,
            RuleType::Custom => QualityDimension::Validity, // 自定义规则默认归类到有效性
        }
    }

    /// 计算维度评分
    fn calculate_dimension_score(
        &self,
        results: &[(&RuleExecutionResult, &QualityRule)],
    ) -> (f64, i32, i32, Vec<RuleScoreDetail>) {
        if results.is_empty() {
            return (100.0, 0, 0, vec![]);
        }

        let rule_count = results.len() as i32;
        let mut passed_rules = 0;
        let mut total_pass_rate = 0.0;
        let mut details = Vec::new();

        for (result, rule) in results {
            if result.passed {
                passed_rules += 1;
            }
            total_pass_rate += result.pass_rate;

            details.push(RuleScoreDetail {
                rule_id: rule.id.clone(),
                rule_name: rule.name.clone(),
                pass_rate: result.pass_rate,
                weight: 1.0 / rule_count as f64, // 同维度内规则等权重
            });
        }

        // 维度分数 = 平均通过率
        let score = total_pass_rate / rule_count as f64;

        (score, rule_count, passed_rules, details)
    }

    /// 计算趋势
    fn calculate_trend(&self, current_score: f64, previous: Option<&QualityScore>) -> ScoreTrend {
        match previous {
            Some(prev) => {
                let diff = current_score - prev.overall_score;
                if diff > 1.0 {
                    ScoreTrend::Up
                } else if diff < -1.0 {
                    ScoreTrend::Down
                } else {
                    ScoreTrend::Stable
                }
            }
            None => ScoreTrend::Unknown,
        }
    }

    /// 生成质量报告
    pub fn generate_report(
        &self,
        tenant_id: &str,
        scores: &[QualityScore],
        issues: &[QualityIssue],
        period_start: chrono::DateTime<chrono::Utc>,
        period_end: chrono::DateTime<chrono::Utc>,
    ) -> QualityReport {
        // 计算当前总体评分
        let overall_score = if scores.is_empty() {
            0.0
        } else {
            scores.iter().map(|s| s.overall_score).sum::<f64>() / scores.len() as f64
        };

        // 获取前一时期的评分（如果有历史数据）
        let previous_score = None; // 实际应从历史数据获取
        let score_change = previous_score.map(|prev: f64| overall_score - prev);

        // 汇总各维度
        let mut dimension_summary: HashMap<QualityDimension, DimensionSummary> = HashMap::new();
        for dim in &[
            QualityDimension::Completeness,
            QualityDimension::Uniqueness,
            QualityDimension::Validity,
            QualityDimension::Consistency,
            QualityDimension::Timeliness,
            QualityDimension::Accuracy,
        ] {
            let dim_scores: Vec<&DimensionScore> = scores
                .iter()
                .filter_map(|s| s.dimension_scores.get(dim))
                .collect();

            let avg_score = if dim_scores.is_empty() {
                0.0
            } else {
                dim_scores.iter().map(|d| d.score).sum::<f64>() / dim_scores.len() as f64
            };

            let rule_count: i32 = dim_scores.iter().map(|d| d.rule_count).sum();
            let passed_count: i32 = dim_scores.iter().map(|d| d.passed_rules).sum();
            let failed_count = rule_count - passed_count;

            // 统计该维度的问题数
            let issue_count = issues
                .iter()
                .filter(|i| {
                    let issue_dim = match i.issue_type {
                        IssueType::MissingData => QualityDimension::Completeness,
                        IssueType::DuplicateData => QualityDimension::Uniqueness,
                        IssueType::InvalidFormat | IssueType::OutOfRange => QualityDimension::Validity,
                        IssueType::ReferenceViolation => QualityDimension::Consistency,
                        IssueType::StaleData => QualityDimension::Timeliness,
                        IssueType::Anomaly | IssueType::Custom => QualityDimension::Accuracy,
                    };
                    &issue_dim == dim
                })
                .count() as i32;

            dimension_summary.insert(
                *dim,
                DimensionSummary {
                    score: avg_score,
                    rule_count,
                    passed_count,
                    failed_count,
                    issue_count,
                },
            );
        }

        // 获取严重问题
        let mut top_issues: Vec<QualityIssue> = issues
            .iter()
            .filter(|i| i.status == IssueStatus::Open)
            .cloned()
            .collect();
        top_issues.sort_by(|a, b| b.severity.cmp(&a.severity));
        top_issues.truncate(10);

        // 生成趋势数据
        let trend_data = self.generate_trend_data(scores);

        QualityReport {
            report_id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            generated_at: chrono::Utc::now(),
            period_start,
            period_end,
            overall_score,
            previous_score,
            score_change,
            dimension_summary,
            top_issues,
            trend_data,
        }
    }

    fn generate_trend_data(&self, scores: &[QualityScore]) -> Vec<TrendPoint> {
        // 按时间排序
        let mut sorted_scores: Vec<&QualityScore> = scores.iter().collect();
        sorted_scores.sort_by(|a, b| a.computed_at.cmp(&b.computed_at));

        sorted_scores
            .iter()
            .map(|s| TrendPoint {
                timestamp: s.computed_at,
                score: s.overall_score,
                issue_count: 0, // 实际应关联问题数
            })
            .collect()
    }
}

impl Default for QualityScorer {
    fn default() -> Self {
        Self::with_default_weights("default")
    }
}

/// 评分汇总器
pub struct ScoreAggregator;

impl ScoreAggregator {
    /// 聚合多个评分
    pub fn aggregate(scores: &[QualityScore]) -> Option<QualityScore> {
        if scores.is_empty() {
            return None;
        }

        let target_id = "aggregated".to_string();
        let overall_score =
            scores.iter().map(|s| s.overall_score).sum::<f64>() / scores.len() as f64;

        // 聚合各维度评分
        let mut dimension_scores: HashMap<QualityDimension, DimensionScore> = HashMap::new();

        for dim in &[
            QualityDimension::Completeness,
            QualityDimension::Uniqueness,
            QualityDimension::Validity,
            QualityDimension::Consistency,
            QualityDimension::Timeliness,
            QualityDimension::Accuracy,
        ] {
            let dim_scores: Vec<&DimensionScore> = scores
                .iter()
                .filter_map(|s| s.dimension_scores.get(dim))
                .collect();

            if !dim_scores.is_empty() {
                let avg_score =
                    dim_scores.iter().map(|d| d.score).sum::<f64>() / dim_scores.len() as f64;
                let avg_weight =
                    dim_scores.iter().map(|d| d.weight).sum::<f64>() / dim_scores.len() as f64;
                let total_rules: i32 = dim_scores.iter().map(|d| d.rule_count).sum();
                let total_passed: i32 = dim_scores.iter().map(|d| d.passed_rules).sum();

                dimension_scores.insert(
                    *dim,
                    DimensionScore {
                        score: avg_score,
                        weight: avg_weight,
                        weighted_score: avg_score * avg_weight,
                        rule_count: total_rules,
                        passed_rules: total_passed,
                        details: vec![],
                    },
                );
            }
        }

        let now = chrono::Utc::now();
        let score_id = uuid::Uuid::new_v4().to_string();
        Some(QualityScore {
            id: score_id.clone(),
            score_id,
            tenant_id: String::new(), // 由调用者设置
            target_id,
            target_type: ScoreTargetType::Dataset,
            overall_score,
            grade: QualityGrade::from_score(overall_score),
            dimension_scores,
            trend: ScoreTrend::Unknown,
            computed_at: now,
            calculated_at: now,
        })
    }

    /// 比较两个评分
    pub fn compare(current: &QualityScore, previous: &QualityScore) -> ScoreComparison {
        let score_diff = current.overall_score - previous.overall_score;
        let mut dimension_diffs: HashMap<QualityDimension, f64> = HashMap::new();

        for (dim, current_score) in &current.dimension_scores {
            if let Some(prev_score) = previous.dimension_scores.get(dim) {
                dimension_diffs.insert(*dim, current_score.score - prev_score.score);
            }
        }

        ScoreComparison {
            score_diff,
            dimension_diffs,
            improved: score_diff > 0.0,
            grade_changed: current.grade != previous.grade,
        }
    }
}

/// 评分比较结果
#[derive(Debug, Clone)]
pub struct ScoreComparison {
    pub score_diff: f64,
    pub dimension_diffs: HashMap<QualityDimension, f64>,
    pub improved: bool,
    pub grade_changed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_results() -> Vec<RuleExecutionResult> {
        vec![
            RuleExecutionResult {
                rule_id: "rule-1".to_string(),
                execution_id: "exec-1".to_string(),
                status: ExecutionStatus::Completed,
                passed: true,
                total_records: 100,
                passed_records: 95,
                failed_records: 5,
                pass_rate: 95.0,
                failed_samples: vec![],
                execution_time_ms: 100,
                executed_at: chrono::Utc::now(),
                error_message: None,
            },
            RuleExecutionResult {
                rule_id: "rule-2".to_string(),
                execution_id: "exec-2".to_string(),
                status: ExecutionStatus::Completed,
                passed: true,
                total_records: 100,
                passed_records: 100,
                failed_records: 0,
                pass_rate: 100.0,
                failed_samples: vec![],
                execution_time_ms: 50,
                executed_at: chrono::Utc::now(),
                error_message: None,
            },
        ]
    }

    fn create_test_rules() -> Vec<QualityRule> {
        vec![
            QualityRule {
                id: "rule-1".to_string(),
                tenant_id: "tenant-1".to_string(),
                name: "Completeness Check".to_string(),
                description: None,
                rule_type: RuleType::Completeness,
                target: RuleTarget {
                    datasource_id: "ds-1".to_string(),
                    table_name: Some("users".to_string()),
                    column_name: Some("name".to_string()),
                    schema_name: None,
                },
                config: RuleConfig::NotNull,
                severity: Severity::Error,
                enabled: true,
                tags: vec![],
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
                created_by: "user-1".to_string(),
            },
            QualityRule {
                id: "rule-2".to_string(),
                tenant_id: "tenant-1".to_string(),
                name: "Uniqueness Check".to_string(),
                description: None,
                rule_type: RuleType::Uniqueness,
                target: RuleTarget {
                    datasource_id: "ds-1".to_string(),
                    table_name: Some("users".to_string()),
                    column_name: Some("id".to_string()),
                    schema_name: None,
                },
                config: RuleConfig::Unique,
                severity: Severity::Error,
                enabled: true,
                tags: vec![],
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
                created_by: "user-1".to_string(),
            },
        ]
    }

    #[test]
    fn test_calculate_score() {
        let scorer = QualityScorer::with_default_weights("tenant-1");
        let results = create_test_results();
        let rules = create_test_rules();

        let score = scorer
            .calculate_score("table-1", ScoreTargetType::Table, &results, &rules, None)
            .unwrap();

        assert!(score.overall_score > 0.0);
        assert!(score.overall_score <= 100.0);
        assert_eq!(score.trend, ScoreTrend::Unknown);
    }

    #[test]
    fn test_quality_grade() {
        assert_eq!(QualityGrade::from_score(95.0), QualityGrade::A);
        assert_eq!(QualityGrade::from_score(85.0), QualityGrade::B);
        assert_eq!(QualityGrade::from_score(75.0), QualityGrade::C);
        assert_eq!(QualityGrade::from_score(65.0), QualityGrade::D);
        assert_eq!(QualityGrade::from_score(55.0), QualityGrade::F);
    }

    #[test]
    fn test_aggregate_scores() {
        let scorer = QualityScorer::with_default_weights("tenant-1");
        let results = create_test_results();
        let rules = create_test_rules();

        let score1 = scorer
            .calculate_score("table-1", ScoreTargetType::Table, &results, &rules, None)
            .unwrap();
        let score2 = scorer
            .calculate_score("table-2", ScoreTargetType::Table, &results, &rules, None)
            .unwrap();

        let aggregated = ScoreAggregator::aggregate(&[score1, score2]);
        assert!(aggregated.is_some());
    }
}
