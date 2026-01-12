//! ETL (Extract, Transform, Load) 流程实体定义
//!
//! 定义数据转换流程的节点、连线和执行状态

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// ETL 流程表
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "etl_pipelines")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: String,

    #[sea_orm(column_type = "Text")]
    pub tenant_id: String,

    #[sea_orm(column_type = "Text")]
    pub workspace_id: Option<String>,

    #[sea_orm(column_type = "Text")]
    pub name: String,

    #[sea_orm(column_type = "Text", nullable)]
    pub description: Option<String>,

    #[sea_orm(column_type = "Text")]
    pub status: String,

    #[sea_orm(column_type = "Json", nullable)]
    pub config: Option<serde_json::Value>,

    #[sea_orm(column_type = "Text", nullable)]
    pub target_dataset_id: Option<String>,

    #[sea_orm(column_type = "Text")]
    pub execution_strategy: String,

    #[sea_orm(column_type = "Text", nullable)]
    pub schedule: Option<String>,

    #[sea_orm(nullable)]
    pub last_execution_at: Option<DateTime>,

    #[sea_orm(column_type = "Text", nullable)]
    pub last_execution_status: Option<String>,

    #[sea_orm(column_type = "Text", nullable)]
    pub last_execution_error: Option<String>,

    #[sea_orm(column_type = "Text")]
    pub created_by: String,

    #[sea_orm(column_type = "Text", nullable)]
    pub updated_by: Option<String>,

    #[sea_orm(created_at)]
    pub created_at: DateTime,

    #[sea_orm(updated_at)]
    pub updated_at: DateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

/// ETL 节点表
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "etl_nodes")]
pub struct NodeModel {
    #[sea_orm(primary_key)]
    pub id: String,

    #[sea_orm(column_type = "Text")]
    pub pipeline_id: String,

    #[sea_orm(column_type = "Text")]
    pub node_type: String,

    #[sea_orm(column_type = "Text")]
    pub name: String,

    #[sea_orm(column_type = "Text", nullable)]
    pub description: Option<String>,

    #[sea_orm(column_type = "Json")]
    pub position: serde_json::Value,

    #[sea_orm(column_type = "Json")]
    pub config: serde_json::Value,

    #[sea_orm(column_type = "Text", nullable)]
    pub data_source_id: Option<String>,

    #[sea_orm(column_type = "Text", nullable)]
    pub sql_query: Option<String>,

    #[sea_orm(column_type = "Text", nullable)]
    pub transform_type: Option<String>,

    #[sea_orm(column_type = "Text", nullable)]
    pub aggregation: Option<String>,

    #[sea_orm(column_type = "Json", nullable)]
    pub order_by: Option<serde_json::Value>,

    #[sea_orm(column_type = "Json", nullable)]
    pub group_by: Option<serde_json::Value>,

    #[sea_orm(column_type = "Text", nullable)]
    pub filter_condition: Option<String>,

    #[sea_orm(column_type = "Boolean", default_value = "true")]
    pub enabled: bool,

    #[sea_orm(created_at)]
    pub created_at: DateTime,

    #[sea_orm(updated_at)]
    pub updated_at: DateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum NodeRelation {}

impl ActiveModelBehavior for NodeActiveModel {}

/// ETL 连线表
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "etl_edges")]
pub struct EdgeModel {
    #[sea_orm(primary_key)]
    pub id: String,

    #[sea_orm(column_type = "Text")]
    pub pipeline_id: String,

    #[sea_orm(column_type = "Text")]
    pub source_node_id: String,

    #[sea_orm(column_type = "Text", nullable)]
    pub source_port: Option<String>,

    #[sea_orm(column_type = "Text")]
    pub target_node_id: String,

    #[sea_orm(column_type = "Text", nullable)]
    pub target_port: Option<String>,

    #[sea_orm(column_type = "Json", nullable)]
    pub config: Option<serde_json::Value>,

    #[sea_orm(created_at)]
    pub created_at: DateTime,

    #[sea_orm(updated_at)]
    pub updated_at: DateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum EdgeRelation {}

impl ActiveModelBehavior for EdgeActiveModel {}

/// ETL 执行历史表
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "etl_executions")]
pub struct ExecutionModel {
    #[sea_orm(primary_key)]
    pub id: String,

    #[sea_orm(column_type = "Text")]
    pub pipeline_id: String,

    #[sea_orm(column_type = "Text")]
    pub status: String,

    #[sea_orm(column_type = "Text")]
    pub trigger_type: String,

    #[sea_orm(column_type = "Text", nullable)]
    pub triggered_by: Option<String>,

    #[sea_orm(nullable)]
    pub started_at: Option<DateTime>,

    #[sea_orm(nullable)]
    pub completed_at: Option<DateTime>,

    #[sea_orm(column_type = "Integer", nullable)]
    pub duration_ms: Option<i64>,

    #[sea_orm(column_type = "Integer", nullable)]
    pub records_processed: Option<i64>,

    #[sea_orm(column_type = "Integer", nullable)]
    pub records_succeeded: Option<i64>,

    #[sea_orm(column_type = "Integer", nullable)]
    pub records_failed: Option<i64>,

    #[sea_orm(column_type = "Text", nullable)]
    pub error_message: Option<String>,

    #[sea_orm(column_type = "Text", nullable)]
    pub error_stack: Option<String>,

    #[sea_orm(column_type = "Json", nullable)]
    pub execution_log: Option<serde_json::Value>,

    #[sea_orm(created_at)]
    pub created_at: DateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum ExecutionRelation {}

impl ActiveModelBehavior for ExecutionActiveModel {}
