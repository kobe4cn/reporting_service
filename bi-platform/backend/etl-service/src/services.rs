//! ETL 流程服务
//!
//! 提供 ETL 流程的业务逻辑和数据处理功能

use std::collections::HashMap;
use polars::prelude::*;

use crate::models::ETLPipeline;
use crate::execution::ETLExecutionError;

/// ETL 流程服务
pub struct ETLPipelineService {
    // 服务状态和依赖
}

impl ETLPipelineService {
    /// 创建新的 ETL 流程服务实例
    pub fn new() -> Self {
        Self {}
    }

    /// 验证 ETL 流程配置
    pub fn validate_pipeline(&self, pipeline: &ETLPipeline) -> Result<(), ETLExecutionError> {
        // 检查节点 ID 唯一性
        let mut node_ids = std::collections::HashSet::new();
        for node in &pipeline.nodes {
            if !node_ids.insert(&node.id) {
                return Err(ETLExecutionError::ValidationFailed(format!(
                    "节点 ID 重复: {}", node.id
                )));
            }
        }

        // 检查连接有效性
        for edge in &pipeline.edges {
            let source_exists = pipeline.nodes.iter().any(|n| n.id == edge.source_node_id);
            let target_exists = pipeline.nodes.iter().any(|n| n.id == edge.target_node_id);

            if !source_exists {
                return Err(ETLExecutionError::ValidationFailed(format!(
                    "连接源节点不存在: {}", edge.source_node_id
                )));
            }

            if !target_exists {
                return Err(ETLExecutionError::ValidationFailed(format!(
                    "连接目标节点不存在: {}", edge.target_node_id
                )));
            }
        }

        Ok(())
    }

    /// 获取流程的拓扑顺序
    pub fn get_topological_order(&self, pipeline: &ETLPipeline) -> Result<Vec<String>, ETLExecutionError> {
        let mut graph: HashMap<String, Vec<String>> = HashMap::new();

        // 初始化图
        for node in &pipeline.nodes {
            graph.insert(node.id.clone(), Vec::new());
        }

        // 添加边
        for edge in &pipeline.edges {
            graph
                .entry(edge.target_node_id.clone())
                .or_insert_with(Vec::new)
                .push(edge.source_node_id.clone());
        }

        // 计算入度
        let mut in_degree: HashMap<String, usize> = HashMap::new();
        for node_id in graph.keys() {
            in_degree.insert(node_id.clone(), 0);
        }

        for dependencies in graph.values() {
            for dep_id in dependencies {
                *in_degree.entry(dep_id.clone()).or_insert(0) += 1;
            }
        }

        // 拓扑排序
        let mut result: Vec<String> = Vec::new();
        let mut queue: Vec<String> = Vec::new();

        for (node_id, degree) in &in_degree {
            if *degree == 0 {
                queue.push(node_id.clone());
            }
        }

        while let Some(node_id) = queue.pop() {
            result.push(node_id.clone());

            if let Some(dependencies) = graph.get(&node_id) {
                for dep_id in dependencies {
                    if let Some(degree) = in_degree.get_mut(dep_id) {
                        *degree -= 1;
                        if *degree == 0 {
                            queue.push(dep_id.clone());
                        }
                    }
                }
            }
        }

        // 检查是否所有节点都已处理
        if result.len() != graph.len() {
            return Err(ETLExecutionError::CircularDependency(
                "存在循环依赖，无法进行拓扑排序".to_string()
            ));
        }

        Ok(result)
    }

    /// 预估流程执行时间
    pub fn estimate_execution_time(&self, pipeline: &ETLPipeline) -> u64 {
        // 基于节点数量的简单估算
        let base_time_per_node = 1000; // 1 秒每个节点
        let complexity_factor = pipeline.edges.len() as u64 * 100; // 每个边增加 100ms

        pipeline.nodes.len() as u64 * base_time_per_node + complexity_factor
    }

    /// 获取流程统计信息
    pub fn get_pipeline_stats(&self, pipeline: &ETLPipeline) -> PipelineStats {
        let node_type_counts = pipeline.nodes.iter()
            .fold(std::collections::HashMap::new(), |mut acc, node| {
                *acc.entry(node.r#type.clone()).or_insert(0) += 1;
                acc
            });

        PipelineStats {
            total_nodes: pipeline.nodes.len(),
            total_edges: pipeline.edges.len(),
            node_type_counts,
            estimated_execution_time: self.estimate_execution_time(pipeline),
        }
    }
}

/// 流程统计信息
#[derive(Debug, serde::Serialize)]
pub struct PipelineStats {
    pub total_nodes: usize,
    pub total_edges: usize,
    pub node_type_counts: HashMap<String, usize>,
    pub estimated_execution_time: u64,
}
