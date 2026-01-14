//! SeaORM 实体定义
//!
//! 数据库实体模型定义

pub mod dataset;
pub mod dataset_version;
pub mod canvas_state;
pub mod etl;

pub use dataset::{Entity as DatasetEntity, Model as DatasetModel, ActiveModel as DatasetActiveModel, Column as DatasetColumn};
pub use dataset_version::{Entity as DatasetVersionEntity, Model as DatasetVersionModel, ActiveModel as DatasetVersionActiveModel, Column as DatasetVersionColumn};
pub use canvas_state::{Entity as CanvasStateEntity, Model as CanvasStateModel, ActiveModel as CanvasStateActiveModel, Column as CanvasStateColumn};

// ETL 实体 re-exports (使用模块化结构)
pub use etl::{
    pipeline, node, edge, execution,
    Pipeline, PipelineActiveModel,
    Node, NodeActiveModel,
    Edge, EdgeActiveModel,
    Execution, ExecutionActiveModel,
};
