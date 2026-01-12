//! # Data Lineage Management
//!
//! 数据血缘追踪模块，包括血缘图构建和影响分析。
//!
//! ## 核心功能
//! - 表级血缘：追踪表与表之间的数据流动关系
//! - 列级血缘：追踪字段级别的转换和映射关系
//! - 影响分析：分析数据变更的下游影响范围
//! - 血缘可视化：支持生成血缘图的可视化数据

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

use crate::models::{
    AffectedAsset, AssetType, ImpactAnalysis, ImpactType, LineageEdge, LineageEdgeType,
    LineageGraph, LineageNode, SensitivityLevel,
};

// ============================================================================
// 列级血缘相关类型
// ============================================================================

/// 列级血缘映射
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnLineage {
    pub id: String,
    pub tenant_id: String,
    /// 源表 ID
    pub source_table_id: String,
    /// 源列名
    pub source_column: String,
    /// 目标表 ID
    pub target_table_id: String,
    /// 目标列名
    pub target_column: String,
    /// 转换类型
    pub transformation_type: ColumnTransformationType,
    /// 转换表达式或描述
    pub transformation_expression: Option<String>,
    /// 置信度 (0-1)
    pub confidence: f64,
    /// 是否通过自动发现
    pub auto_discovered: bool,
    /// 发现来源（SQL 解析、ETL 元数据等）
    pub discovery_source: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 列转换类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnTransformationType {
    /// 直接复制
    DirectCopy,
    /// 类型转换
    TypeCast,
    /// 字符串操作
    StringOperation,
    /// 数学运算
    MathOperation,
    /// 聚合函数
    Aggregation,
    /// 条件表达式
    Conditional,
    /// 连接操作
    Join,
    /// 窗口函数
    WindowFunction,
    /// 自定义 UDF
    UserDefinedFunction,
    /// 常量赋值
    Constant,
    /// 未知
    Unknown,
}

/// 列级血缘图
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnLineageGraph {
    pub table_id: String,
    pub column_name: String,
    /// 上游列（数据来源）
    pub upstream_columns: Vec<ColumnLineageNode>,
    /// 下游列（数据去向）
    pub downstream_columns: Vec<ColumnLineageNode>,
    /// 列之间的边
    pub edges: Vec<ColumnLineage>,
    pub generated_at: DateTime<Utc>,
}

/// 列级血缘节点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnLineageNode {
    pub table_id: String,
    pub table_name: String,
    pub column_name: String,
    pub data_type: Option<String>,
    /// 到根节点的距离
    pub distance: i32,
    /// 转换路径描述
    pub transformation_path: Option<String>,
}

// ============================================================================
// 增强的影响分析
// ============================================================================

/// 详细影响分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailedImpactAnalysis {
    pub source_asset_id: String,
    pub source_asset_name: String,
    /// 表级影响
    pub table_impact: TableImpact,
    /// 列级影响（如果指定了列）
    pub column_impact: Option<ColumnImpact>,
    /// 报表影响
    pub report_impact: Vec<ReportImpact>,
    /// 业务流程影响
    pub business_impact: Vec<BusinessImpact>,
    /// 风险评估
    pub risk_assessment: RiskAssessment,
    /// 建议操作
    pub recommendations: Vec<String>,
    pub analyzed_at: DateTime<Utc>,
}

/// 表级影响
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableImpact {
    /// 直接下游表
    pub direct_downstream: Vec<ImpactedTable>,
    /// 间接下游表
    pub indirect_downstream: Vec<ImpactedTable>,
    /// 按资产类型统计
    pub by_type: HashMap<AssetType, i32>,
    /// 按敏感级别统计
    pub by_sensitivity: HashMap<String, i32>,
    pub total_affected: i32,
}

/// 受影响的表
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactedTable {
    pub asset_id: String,
    pub asset_name: String,
    pub asset_type: AssetType,
    /// 影响距离
    pub distance: i32,
    /// 影响路径
    pub impact_path: Vec<String>,
    /// 敏感级别
    pub sensitivity_level: Option<String>,
    /// 所属数据源
    pub datasource_id: Option<String>,
    /// 影响的列（如果能确定）
    pub affected_columns: Vec<String>,
}

/// 列级影响
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnImpact {
    pub source_column: String,
    /// 受影响的列列表
    pub affected_columns: Vec<AffectedColumn>,
    /// 总影响列数
    pub total_affected: i32,
}

/// 受影响的列
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AffectedColumn {
    pub table_id: String,
    pub table_name: String,
    pub column_name: String,
    pub transformation_type: ColumnTransformationType,
    pub distance: i32,
}

/// 报表影响
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportImpact {
    pub report_id: String,
    pub report_name: String,
    /// 影响类型：数据变更、格式变更等
    pub impact_type: String,
    /// 影响程度：高、中、低
    pub severity: String,
    /// 使用的字段
    pub used_columns: Vec<String>,
}

/// 业务流程影响
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessImpact {
    pub process_name: String,
    pub process_owner: Option<String>,
    pub impact_description: String,
    pub severity: String,
}

/// 风险评估
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessment {
    /// 风险等级：Critical, High, Medium, Low
    pub risk_level: String,
    /// 风险分数 (0-100)
    pub risk_score: f64,
    /// 风险因素
    pub risk_factors: Vec<RiskFactor>,
    /// 合规风险
    pub compliance_risks: Vec<String>,
}

/// 风险因素
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskFactor {
    pub factor: String,
    pub description: String,
    pub weight: f64,
}

// ============================================================================
// 血缘发现和同步
// ============================================================================

/// 血缘发现请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineageDiscoveryRequest {
    pub tenant_id: String,
    /// 发现来源
    pub source: DiscoverySource,
    /// SQL 语句（如果来源是 SQL 解析）
    pub sql_statement: Option<String>,
    /// ETL 作业 ID（如果来源是 ETL）
    pub etl_job_id: Option<String>,
    /// 是否覆盖现有血缘
    pub overwrite: bool,
}

/// 发现来源
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverySource {
    /// SQL 解析
    SqlParsing,
    /// ETL 工具元数据
    EtlMetadata,
    /// 查询日志分析
    QueryLogAnalysis,
    /// 手动录入
    ManualEntry,
    /// API 导入
    ApiImport,
}

/// 血缘发现结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineageDiscoveryResult {
    pub request_id: String,
    /// 发现的表级血缘数量
    pub table_edges_discovered: i32,
    /// 发现的列级血缘数量
    pub column_edges_discovered: i32,
    /// 新增的节点
    pub new_nodes: Vec<String>,
    /// 新增的边
    pub new_edges: Vec<String>,
    /// 更新的边
    pub updated_edges: Vec<String>,
    /// 发现过程中的警告
    pub warnings: Vec<String>,
    pub discovered_at: DateTime<Utc>,
}

// ============================================================================
// Errors
// ============================================================================

/// 血缘操作错误
#[derive(Debug, Error)]
pub enum LineageError {
    #[error("Node not found: {0}")]
    NodeNotFound(String),

    #[error("Edge not found: {0}")]
    EdgeNotFound(String),

    #[error("Cycle detected in lineage")]
    CycleDetected,

    #[error("Invalid lineage operation: {0}")]
    InvalidOperation(String),
}

// ============================================================================
// Lineage Repository
// ============================================================================

/// 血缘仓库 trait
#[async_trait]
pub trait LineageRepository: Send + Sync {
    async fn add_node(&self, node: LineageNode) -> Result<LineageNode, LineageError>;
    async fn get_node(&self, id: &str) -> Result<Option<LineageNode>, LineageError>;
    async fn get_node_by_asset_id(&self, asset_id: &str) -> Result<Option<LineageNode>, LineageError>;
    async fn add_edge(&self, edge: LineageEdge) -> Result<LineageEdge, LineageError>;
    async fn get_edges_from(&self, source_id: &str) -> Result<Vec<LineageEdge>, LineageError>;
    async fn get_edges_to(&self, target_id: &str) -> Result<Vec<LineageEdge>, LineageError>;
    async fn delete_node(&self, id: &str) -> Result<bool, LineageError>;
    async fn delete_edge(&self, id: &str) -> Result<bool, LineageError>;
}

/// 内存血缘仓库
pub struct InMemoryLineageRepository {
    nodes: Arc<RwLock<HashMap<String, LineageNode>>>,
    edges: Arc<RwLock<HashMap<String, LineageEdge>>>,
}

impl InMemoryLineageRepository {
    pub fn new() -> Self {
        Self {
            nodes: Arc::new(RwLock::new(HashMap::new())),
            edges: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryLineageRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl LineageRepository for InMemoryLineageRepository {
    async fn add_node(&self, node: LineageNode) -> Result<LineageNode, LineageError> {
        let mut nodes = self.nodes.write().await;
        nodes.insert(node.id.clone(), node.clone());
        Ok(node)
    }

    async fn get_node(&self, id: &str) -> Result<Option<LineageNode>, LineageError> {
        let nodes = self.nodes.read().await;
        Ok(nodes.get(id).cloned())
    }

    async fn get_node_by_asset_id(&self, asset_id: &str) -> Result<Option<LineageNode>, LineageError> {
        let nodes = self.nodes.read().await;
        Ok(nodes.values().find(|n| n.asset_id == asset_id).cloned())
    }

    async fn add_edge(&self, edge: LineageEdge) -> Result<LineageEdge, LineageError> {
        let mut edges = self.edges.write().await;
        edges.insert(edge.id.clone(), edge.clone());
        Ok(edge)
    }

    async fn get_edges_from(&self, source_id: &str) -> Result<Vec<LineageEdge>, LineageError> {
        let edges = self.edges.read().await;
        let result: Vec<_> = edges
            .values()
            .filter(|e| e.source_id == source_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn get_edges_to(&self, target_id: &str) -> Result<Vec<LineageEdge>, LineageError> {
        let edges = self.edges.read().await;
        let result: Vec<_> = edges
            .values()
            .filter(|e| e.target_id == target_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn delete_node(&self, id: &str) -> Result<bool, LineageError> {
        let mut nodes = self.nodes.write().await;
        Ok(nodes.remove(id).is_some())
    }

    async fn delete_edge(&self, id: &str) -> Result<bool, LineageError> {
        let mut edges = self.edges.write().await;
        Ok(edges.remove(id).is_some())
    }
}

// ============================================================================
// Lineage Manager (具体实现)
// ============================================================================

/// 血缘管理器（用于独立使用，不通过 handlers）
pub struct LineageManager {
    repository: Arc<dyn LineageRepository>,
}

impl LineageManager {
    pub fn new(repository: Arc<dyn LineageRepository>) -> Self {
        Self { repository }
    }

    pub fn with_in_memory() -> Self {
        Self::new(Arc::new(InMemoryLineageRepository::new()))
    }

    // ========================================================================
    // Node Operations
    // ========================================================================

    /// 注册血缘节点
    pub async fn register_node(
        &self,
        asset_id: &str,
        asset_name: &str,
        asset_type: AssetType,
        datasource_id: Option<String>,
        metadata: HashMap<String, serde_json::Value>,
    ) -> Result<LineageNode, LineageError> {
        let node = LineageNode {
            id: uuid::Uuid::new_v4().to_string(),
            asset_id: asset_id.to_string(),
            asset_name: asset_name.to_string(),
            asset_type,
            datasource_id,
            metadata,
        };
        self.repository.add_node(node).await
    }

    /// 获取节点
    pub async fn get_node(&self, id: &str) -> Result<Option<LineageNode>, LineageError> {
        self.repository.get_node(id).await
    }

    /// 删除节点
    pub async fn delete_node(&self, id: &str) -> Result<bool, LineageError> {
        self.repository.delete_node(id).await
    }

    // ========================================================================
    // Edge Operations
    // ========================================================================

    /// 添加血缘边
    pub async fn add_edge(
        &self,
        source_id: &str,
        target_id: &str,
        edge_type: LineageEdgeType,
        transformation: Option<String>,
        confidence: f64,
    ) -> Result<LineageEdge, LineageError> {
        // 检查是否会形成环
        if self.would_create_cycle(source_id, target_id).await? {
            return Err(LineageError::CycleDetected);
        }

        let edge = LineageEdge {
            id: uuid::Uuid::new_v4().to_string(),
            source_id: source_id.to_string(),
            target_id: target_id.to_string(),
            edge_type,
            transformation,
            confidence,
            metadata: HashMap::new(),
            created_at: Utc::now(),
        };
        self.repository.add_edge(edge).await
    }

    /// 检查添加边是否会形成环
    async fn would_create_cycle(&self, source_id: &str, target_id: &str) -> Result<bool, LineageError> {
        // 从 target 开始 BFS，检查是否能到达 source
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back(target_id.to_string());

        while let Some(current) = queue.pop_front() {
            if current == source_id {
                return Ok(true);
            }
            if visited.contains(&current) {
                continue;
            }
            visited.insert(current.clone());

            let edges = self.repository.get_edges_from(&current).await?;
            for edge in edges {
                queue.push_back(edge.target_id);
            }
        }

        Ok(false)
    }

    /// 删除边
    pub async fn delete_edge(&self, id: &str) -> Result<bool, LineageError> {
        self.repository.delete_edge(id).await
    }

    // ========================================================================
    // Lineage Graph
    // ========================================================================

    /// 获取上游血缘（数据来源）
    pub async fn get_upstream(
        &self,
        asset_id: &str,
        max_depth: i32,
    ) -> Result<LineageGraph, LineageError> {
        self.traverse_lineage(asset_id, max_depth, true).await
    }

    /// 获取下游血缘（数据去向）
    pub async fn get_downstream(
        &self,
        asset_id: &str,
        max_depth: i32,
    ) -> Result<LineageGraph, LineageError> {
        self.traverse_lineage(asset_id, max_depth, false).await
    }

    /// 获取完整血缘图
    pub async fn get_full_lineage(
        &self,
        asset_id: &str,
        max_depth: i32,
    ) -> Result<LineageGraph, LineageError> {
        let upstream = self.get_upstream(asset_id, max_depth).await?;
        let downstream = self.get_downstream(asset_id, max_depth).await?;

        // 合并上下游
        let mut nodes = upstream.nodes;
        let mut edges = upstream.edges;
        let mut node_ids: HashSet<String> = nodes.iter().map(|n| n.id.clone()).collect();
        let mut edge_ids: HashSet<String> = edges.iter().map(|e| e.id.clone()).collect();

        for node in downstream.nodes {
            if !node_ids.contains(&node.id) {
                node_ids.insert(node.id.clone());
                nodes.push(node);
            }
        }

        for edge in downstream.edges {
            if !edge_ids.contains(&edge.id) {
                edge_ids.insert(edge.id.clone());
                edges.push(edge);
            }
        }

        Ok(LineageGraph {
            root_asset_id: asset_id.to_string(),
            nodes,
            edges,
            depth: max_depth,
            generated_at: Utc::now(),
        })
    }

    /// 遍历血缘
    async fn traverse_lineage(
        &self,
        asset_id: &str,
        max_depth: i32,
        upstream: bool,
    ) -> Result<LineageGraph, LineageError> {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let mut visited = HashSet::new();
        let mut queue: VecDeque<(String, i32)> = VecDeque::new();

        // 获取根节点
        if let Some(root_node) = self.find_node_by_asset(asset_id).await? {
            nodes.push(root_node.clone());
            queue.push_back((root_node.id.clone(), 0));
        }

        while let Some((current_id, depth)) = queue.pop_front() {
            if depth >= max_depth || visited.contains(&current_id) {
                continue;
            }
            visited.insert(current_id.clone());

            let current_edges = if upstream {
                self.repository.get_edges_to(&current_id).await?
            } else {
                self.repository.get_edges_from(&current_id).await?
            };

            for edge in current_edges {
                edges.push(edge.clone());

                let next_id = if upstream {
                    &edge.source_id
                } else {
                    &edge.target_id
                };

                if !visited.contains(next_id) {
                    if let Some(node) = self.repository.get_node(next_id).await? {
                        nodes.push(node);
                        queue.push_back((next_id.clone(), depth + 1));
                    }
                }
            }
        }

        Ok(LineageGraph {
            root_asset_id: asset_id.to_string(),
            nodes,
            edges,
            depth: max_depth,
            generated_at: Utc::now(),
        })
    }

    /// 根据资产 ID 查找节点
    async fn find_node_by_asset(&self, asset_id: &str) -> Result<Option<LineageNode>, LineageError> {
        self.repository.get_node_by_asset_id(asset_id).await
    }

    // ========================================================================
    // Impact Analysis
    // ========================================================================

    /// 执行影响分析
    pub async fn analyze_impact(
        &self,
        asset_id: &str,
        max_depth: i32,
        sensitivity_map: &HashMap<String, SensitivityLevel>,
    ) -> Result<ImpactAnalysis, LineageError> {
        let downstream = self.get_downstream(asset_id, max_depth).await?;

        let mut affected_assets = Vec::new();
        let mut by_type: HashMap<AssetType, i32> = HashMap::new();
        let mut by_sensitivity: HashMap<SensitivityLevel, i32> = HashMap::new();

        // 计算每个节点的距离
        let distances = self.calculate_distances(asset_id, &downstream).await;

        for node in &downstream.nodes {
            if node.asset_id == asset_id {
                continue; // 跳过源节点
            }

            let distance = distances.get(&node.id).copied().unwrap_or(1);
            let impact_type = match distance {
                1 => ImpactType::Direct,
                2..=3 => ImpactType::Indirect,
                _ => ImpactType::Potential,
            };

            let sensitivity = sensitivity_map.get(&node.asset_id).copied();

            affected_assets.push(AffectedAsset {
                asset_id: node.asset_id.clone(),
                asset_name: node.asset_name.clone(),
                asset_type: node.asset_type,
                distance,
                impact_type,
                sensitivity_level: sensitivity,
            });

            *by_type.entry(node.asset_type).or_insert(0) += 1;
            if let Some(level) = sensitivity {
                *by_sensitivity.entry(level).or_insert(0) += 1;
            }
        }

        // 按距离排序
        affected_assets.sort_by_key(|a| a.distance);

        Ok(ImpactAnalysis {
            source_asset_id: asset_id.to_string(),
            affected_assets,
            total_downstream: downstream.nodes.len() as i32 - 1,
            by_type,
            by_sensitivity,
            analyzed_at: Utc::now(),
        })
    }

    /// 计算从源节点到各节点的距离
    async fn calculate_distances(
        &self,
        source_id: &str,
        graph: &LineageGraph,
    ) -> HashMap<String, i32> {
        let mut distances = HashMap::new();
        let mut queue = VecDeque::new();

        // 找到源节点
        for node in &graph.nodes {
            if node.asset_id == source_id {
                queue.push_back((node.id.clone(), 0));
                distances.insert(node.id.clone(), 0);
                break;
            }
        }

        // BFS 计算距离
        let edge_map: HashMap<String, Vec<&LineageEdge>> = graph
            .edges
            .iter()
            .fold(HashMap::new(), |mut acc, edge| {
                acc.entry(edge.source_id.clone()).or_default().push(edge);
                acc
            });

        while let Some((current, dist)) = queue.pop_front() {
            if let Some(edges) = edge_map.get(&current) {
                for edge in edges {
                    if !distances.contains_key(&edge.target_id) {
                        distances.insert(edge.target_id.clone(), dist + 1);
                        queue.push_back((edge.target_id.clone(), dist + 1));
                    }
                }
            }
        }

        distances
    }

    // ========================================================================
    // Lineage Queries
    // ========================================================================

    /// 查找两个资产之间的路径
    pub async fn find_path(
        &self,
        source_id: &str,
        target_id: &str,
    ) -> Result<Option<Vec<LineageEdge>>, LineageError> {
        let mut visited = HashSet::new();
        let mut queue: VecDeque<(String, Vec<LineageEdge>)> = VecDeque::new();
        queue.push_back((source_id.to_string(), Vec::new()));

        while let Some((current, path)) = queue.pop_front() {
            if current == target_id {
                return Ok(Some(path));
            }
            if visited.contains(&current) {
                continue;
            }
            visited.insert(current.clone());

            let edges = self.repository.get_edges_from(&current).await?;
            for edge in edges {
                let mut new_path = path.clone();
                new_path.push(edge.clone());
                queue.push_back((edge.target_id, new_path));
            }
        }

        Ok(None)
    }

    /// 获取所有根节点（没有上游的节点）
    pub async fn get_root_nodes(&self) -> Result<Vec<LineageNode>, LineageError> {
        // 简化实现：返回空列表
        // 实际实现需要遍历所有节点，找出没有入边的节点
        Ok(Vec::new())
    }

    /// 获取所有叶子节点（没有下游的节点）
    pub async fn get_leaf_nodes(&self) -> Result<Vec<LineageNode>, LineageError> {
        // 简化实现：返回空列表
        Ok(Vec::new())
    }
}

impl Default for LineageManager {
    fn default() -> Self {
        Self::with_in_memory()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup_test_lineage() -> LineageManager {
        let service = LineageManager::with_in_memory();

        // 创建节点
        let node1 = service
            .register_node("table-1", "source_table", AssetType::Table, Some("ds-1".to_string()), HashMap::new())
            .await
            .unwrap();

        let node2 = service
            .register_node("table-2", "transform_table", AssetType::Table, Some("ds-1".to_string()), HashMap::new())
            .await
            .unwrap();

        let node3 = service
            .register_node("report-1", "sales_report", AssetType::Report, None, HashMap::new())
            .await
            .unwrap();

        // 创建边
        service
            .add_edge(&node1.id, &node2.id, LineageEdgeType::Transformation, Some("ETL".to_string()), 1.0)
            .await
            .unwrap();

        service
            .add_edge(&node2.id, &node3.id, LineageEdgeType::Derivation, None, 1.0)
            .await
            .unwrap();

        service
    }

    #[tokio::test]
    async fn test_lineage_node_operations() {
        let service = LineageManager::with_in_memory();

        let node = service
            .register_node("asset-1", "test_table", AssetType::Table, Some("ds-1".to_string()), HashMap::new())
            .await
            .unwrap();

        assert_eq!(node.asset_name, "test_table");

        let fetched = service.get_node(&node.id).await.unwrap().unwrap();
        assert_eq!(fetched.asset_id, "asset-1");
    }

    #[tokio::test]
    async fn test_lineage_edge_operations() {
        let service = LineageManager::with_in_memory();

        let node1 = service
            .register_node("asset-1", "source", AssetType::Table, None, HashMap::new())
            .await
            .unwrap();

        let node2 = service
            .register_node("asset-2", "target", AssetType::Table, None, HashMap::new())
            .await
            .unwrap();

        let edge = service
            .add_edge(&node1.id, &node2.id, LineageEdgeType::DirectCopy, None, 1.0)
            .await
            .unwrap();

        assert_eq!(edge.source_id, node1.id);
        assert_eq!(edge.target_id, node2.id);
    }

    #[tokio::test]
    async fn test_cycle_detection() {
        let service = LineageManager::with_in_memory();

        let node1 = service
            .register_node("asset-1", "node1", AssetType::Table, None, HashMap::new())
            .await
            .unwrap();

        let node2 = service
            .register_node("asset-2", "node2", AssetType::Table, None, HashMap::new())
            .await
            .unwrap();

        service
            .add_edge(&node1.id, &node2.id, LineageEdgeType::DirectCopy, None, 1.0)
            .await
            .unwrap();

        // 尝试创建环
        let result = service
            .add_edge(&node2.id, &node1.id, LineageEdgeType::DirectCopy, None, 1.0)
            .await;

        assert!(matches!(result, Err(LineageError::CycleDetected)));
    }

    #[tokio::test]
    async fn test_impact_analysis() {
        let service = setup_test_lineage().await;

        let sensitivity_map = HashMap::new();
        let analysis = service
            .analyze_impact("table-1", 5, &sensitivity_map)
            .await
            .unwrap();

        assert!(!analysis.affected_assets.is_empty());
    }
}

// ============================================================================
// Lineage Service Trait (for handlers integration)
// ============================================================================

use crate::config::LineageConfig;

/// 血缘追踪请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineageTraceRequest {
    pub tenant_id: String,
    pub source_asset_id: String,
    pub target_asset_id: Option<String>,
    pub direction: LineageDirection,
    pub max_depth: Option<i32>,
}

/// 血缘方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineageDirection {
    Upstream,
    Downstream,
    Both,
}

/// 血缘追踪结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineageTraceResult {
    pub source_asset_id: String,
    pub target_asset_id: Option<String>,
    pub graph: LineageGraph,
    pub path: Option<Vec<LineageEdge>>,
}

/// 统一的 Lineage 服务 trait
#[async_trait]
pub trait LineageService: Send + Sync {
    async fn get_upstream(&self, tenant_id: &str, asset_id: &str, depth: i32) -> crate::error::Result<LineageGraph>;
    async fn get_downstream(&self, tenant_id: &str, asset_id: &str, depth: i32) -> crate::error::Result<LineageGraph>;
    async fn add_edge(&self, tenant_id: &str, edge: LineageEdge) -> crate::error::Result<String>;
    async fn analyze_impact(&self, tenant_id: &str, asset_id: &str) -> crate::error::Result<ImpactAnalysis>;
    async fn trace_lineage(&self, request: LineageTraceRequest) -> crate::error::Result<LineageTraceResult>;
}

/// Lineage 服务实现
pub struct LineageServiceImpl {
    config: LineageConfig,
    nodes: Arc<RwLock<HashMap<String, LineageNode>>>,
    edges: Arc<RwLock<HashMap<String, LineageEdge>>>,
}

impl LineageServiceImpl {
    pub fn new(config: LineageConfig) -> Self {
        Self {
            config,
            nodes: Arc::new(RwLock::new(HashMap::new())),
            edges: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    async fn traverse(&self, asset_id: &str, depth: i32, upstream: bool) -> crate::error::Result<LineageGraph> {
        let nodes_storage = self.nodes.read().await;
        let edges_storage = self.edges.read().await;

        let mut result_nodes = Vec::new();
        let mut result_edges = Vec::new();
        let mut visited = HashSet::new();
        let mut queue: VecDeque<(String, i32)> = VecDeque::new();

        if let Some(root) = nodes_storage.get(asset_id) {
            result_nodes.push(root.clone());
            queue.push_back((asset_id.to_string(), 0));
        }

        while let Some((current_id, current_depth)) = queue.pop_front() {
            if current_depth >= depth || visited.contains(&current_id) {
                continue;
            }
            visited.insert(current_id.clone());

            for edge in edges_storage.values() {
                let (next_id, should_include) = if upstream {
                    (&edge.source_id, edge.target_id == current_id)
                } else {
                    (&edge.target_id, edge.source_id == current_id)
                };

                if should_include && !visited.contains(next_id) {
                    result_edges.push(edge.clone());
                    if let Some(node) = nodes_storage.get(next_id) {
                        result_nodes.push(node.clone());
                        queue.push_back((next_id.clone(), current_depth + 1));
                    }
                }
            }
        }

        Ok(LineageGraph {
            root_asset_id: asset_id.to_string(),
            nodes: result_nodes,
            edges: result_edges,
            depth,
            generated_at: Utc::now(),
        })
    }
}

#[async_trait]
impl LineageService for LineageServiceImpl {
    async fn get_upstream(&self, _tenant_id: &str, asset_id: &str, depth: i32) -> crate::error::Result<LineageGraph> {
        let max_depth = depth.min(self.config.max_depth);
        self.traverse(asset_id, max_depth, true).await
    }

    async fn get_downstream(&self, _tenant_id: &str, asset_id: &str, depth: i32) -> crate::error::Result<LineageGraph> {
        let max_depth = depth.min(self.config.max_depth);
        self.traverse(asset_id, max_depth, false).await
    }

    async fn add_edge(&self, _tenant_id: &str, edge: LineageEdge) -> crate::error::Result<String> {
        let edge_id = edge.id.clone();

        // 确保源和目标节点存在
        let mut nodes = self.nodes.write().await;
        if !nodes.contains_key(&edge.source_id) {
            nodes.insert(edge.source_id.clone(), LineageNode {
                id: edge.source_id.clone(),
                asset_id: edge.source_id.clone(),
                asset_name: edge.source_id.clone(),
                asset_type: AssetType::Table,
                datasource_id: None,
                metadata: HashMap::new(),
            });
        }
        if !nodes.contains_key(&edge.target_id) {
            nodes.insert(edge.target_id.clone(), LineageNode {
                id: edge.target_id.clone(),
                asset_id: edge.target_id.clone(),
                asset_name: edge.target_id.clone(),
                asset_type: AssetType::Table,
                datasource_id: None,
                metadata: HashMap::new(),
            });
        }
        drop(nodes);

        let mut edges = self.edges.write().await;
        edges.insert(edge_id.clone(), edge);
        Ok(edge_id)
    }

    async fn analyze_impact(&self, _tenant_id: &str, asset_id: &str) -> crate::error::Result<ImpactAnalysis> {
        let downstream = self.traverse(asset_id, self.config.max_depth, false).await?;

        let mut by_type: HashMap<AssetType, i32> = HashMap::new();
        let affected_assets: Vec<AffectedAsset> = downstream
            .nodes
            .iter()
            .filter(|n| n.asset_id != asset_id)
            .enumerate()
            .map(|(i, node)| {
                *by_type.entry(node.asset_type).or_default() += 1;
                AffectedAsset {
                    asset_id: node.asset_id.clone(),
                    asset_name: node.asset_name.clone(),
                    asset_type: node.asset_type,
                    distance: (i + 1) as i32,
                    impact_type: if i < 1 { ImpactType::Direct } else { ImpactType::Indirect },
                    sensitivity_level: None,
                }
            })
            .collect();

        Ok(ImpactAnalysis {
            source_asset_id: asset_id.to_string(),
            affected_assets: affected_assets.clone(),
            total_downstream: affected_assets.len() as i32,
            by_type,
            by_sensitivity: HashMap::new(),
            analyzed_at: Utc::now(),
        })
    }

    async fn trace_lineage(&self, request: LineageTraceRequest) -> crate::error::Result<LineageTraceResult> {
        let depth = request.max_depth.unwrap_or(self.config.max_depth);
        let graph = match request.direction {
            LineageDirection::Upstream => self.traverse(&request.source_asset_id, depth, true).await?,
            LineageDirection::Downstream => self.traverse(&request.source_asset_id, depth, false).await?,
            LineageDirection::Both => {
                let upstream = self.traverse(&request.source_asset_id, depth, true).await?;
                let downstream = self.traverse(&request.source_asset_id, depth, false).await?;

                let mut nodes = upstream.nodes;
                let mut edges = upstream.edges;
                let node_ids: HashSet<String> = nodes.iter().map(|n| n.id.clone()).collect();
                let edge_ids: HashSet<String> = edges.iter().map(|e| e.id.clone()).collect();

                for node in downstream.nodes {
                    if !node_ids.contains(&node.id) {
                        nodes.push(node);
                    }
                }
                for edge in downstream.edges {
                    if !edge_ids.contains(&edge.id) {
                        edges.push(edge);
                    }
                }

                LineageGraph {
                    root_asset_id: request.source_asset_id.clone(),
                    nodes,
                    edges,
                    depth,
                    generated_at: Utc::now(),
                }
            }
        };

        Ok(LineageTraceResult {
            source_asset_id: request.source_asset_id,
            target_asset_id: request.target_asset_id,
            graph,
            path: None,
        })
    }
}
