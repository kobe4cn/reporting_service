//! ETL 相关数据模型
//!
//! 定义 ETL 流程、节点、连接等核心数据结构

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// ETL 流程
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ETLPipeline {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub nodes: Vec<ETLNode>,
    pub edges: Vec<ETLEdge>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub created_by: String,
    pub version: Option<i32>,
    pub status: String,
    pub tags: Option<Vec<String>>,
}

/// ETL 节点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ETLNode {
    pub id: String,
    pub r#type: String,
    pub name: String,
    pub description: Option<String>,
    pub position: NodePosition,
    pub config: serde_json::Value,
    pub input_ports: Vec<NodePort>,
    pub output_ports: Vec<NodePort>,
    pub input_schema: Option<FieldSchema>,
    pub output_schema: Option<FieldSchema>,
}

/// ETL 连接
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ETLEdge {
    pub id: String,
    pub source_node_id: String,
    pub source_port_id: String,
    pub target_node_id: String,
    pub target_port_id: String,
    pub label: Option<String>,
    pub style: Option<EdgeStyle>,
}

/// 节点位置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodePosition {
    pub x: i32,
    pub y: i32,
}

/// 节点端口
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodePort {
    pub id: String,
    pub name: String,
    pub r#type: String,
    pub data_type: Option<String>,
    pub schema: Option<FieldSchema>,
    pub required: Option<bool>,
    pub multiple: Option<bool>,
}

/// 边样式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeStyle {
    pub color: Option<String>,
    pub stroke_width: Option<i32>,
    pub animated: Option<bool>,
}

/// 字段模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldSchema {
    pub name: String,
    pub data_type: String,
    pub nullable: Option<bool>,
    pub description: Option<String>,
    pub default_value: Option<serde_json::Value>,
}
