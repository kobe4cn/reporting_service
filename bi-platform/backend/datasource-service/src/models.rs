//! 数据源服务数据模型
//!
//! 使用 SeaORM 定义数据库实体

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// 数据源状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(32))")]
pub enum DataSourceStatus {
    #[sea_orm(string_value = "pending")]
    Pending,
    #[sea_orm(string_value = "connected")]
    Connected,
    #[sea_orm(string_value = "disconnected")]
    Disconnected,
    #[sea_orm(string_value = "error")]
    Error,
}

impl Default for DataSourceStatus {
    fn default() -> Self {
        Self::Pending
    }
}

/// 数据源实体
pub mod datasource {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "datasources")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub tenant_id: String,
        pub name: String,
        pub description: Option<String>,
        pub source_type: String,
        /// 连接配置 (加密存储)
        #[sea_orm(column_type = "JsonBinary")]
        pub connection_config: Json,
        pub status: DataSourceStatus,
        pub last_sync_at: Option<DateTime<Utc>>,
        pub last_test_at: Option<DateTime<Utc>>,
        pub last_error: Option<String>,
        pub created_by: String,
        pub created_at: DateTime<Utc>,
        pub updated_at: DateTime<Utc>,
        pub deleted_at: Option<DateTime<Utc>>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(has_many = "super::schema_metadata::Entity")]
        Schemas,
        #[sea_orm(has_many = "super::table_metadata::Entity")]
        Tables,
    }

    impl Related<super::schema_metadata::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Schemas.def()
        }
    }

    impl Related<super::table_metadata::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Tables.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}

/// Schema 元数据实体
pub mod schema_metadata {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "schema_metadata")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub datasource_id: String,
        pub name: String,
        pub is_system: bool,
        pub synced_at: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(
            belongs_to = "super::datasource::Entity",
            from = "Column::DatasourceId",
            to = "super::datasource::Column::Id"
        )]
        DataSource,
    }

    impl Related<super::datasource::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::DataSource.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}

/// 表元数据实体
pub mod table_metadata {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "table_metadata")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub datasource_id: String,
        pub schema_name: String,
        pub name: String,
        pub table_type: String,
        pub row_count: Option<i64>,
        pub comment: Option<String>,
        pub synced_at: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(
            belongs_to = "super::datasource::Entity",
            from = "Column::DatasourceId",
            to = "super::datasource::Column::Id"
        )]
        DataSource,
        #[sea_orm(has_many = "super::column_metadata::Entity")]
        Columns,
    }

    impl Related<super::datasource::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::DataSource.def()
        }
    }

    impl Related<super::column_metadata::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Columns.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}

/// 列元数据实体
pub mod column_metadata {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "column_metadata")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub table_id: String,
        pub name: String,
        pub ordinal_position: i32,
        pub data_type: String,
        pub character_max_length: Option<i64>,
        pub numeric_precision: Option<i32>,
        pub numeric_scale: Option<i32>,
        pub nullable: bool,
        pub default_value: Option<String>,
        pub is_primary_key: bool,
        pub is_foreign_key: bool,
        pub comment: Option<String>,
        pub synced_at: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(
            belongs_to = "super::table_metadata::Entity",
            from = "Column::TableId",
            to = "super::table_metadata::Column::Id"
        )]
        Table,
    }

    impl Related<super::table_metadata::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Table.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}

/// 数据源同步历史
pub mod sync_history {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
    #[sea_orm(rs_type = "String", db_type = "String(StringLen::N(32))")]
    pub enum SyncStatus {
        #[sea_orm(string_value = "running")]
        Running,
        #[sea_orm(string_value = "completed")]
        Completed,
        #[sea_orm(string_value = "failed")]
        Failed,
    }

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "sync_history")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub datasource_id: String,
        pub status: SyncStatus,
        pub schemas_synced: i32,
        pub tables_synced: i32,
        pub columns_synced: i32,
        pub started_at: DateTime<Utc>,
        pub completed_at: Option<DateTime<Utc>>,
        pub error_message: Option<String>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(
            belongs_to = "super::datasource::Entity",
            from = "Column::DatasourceId",
            to = "super::datasource::Column::Id"
        )]
        DataSource,
    }

    impl Related<super::datasource::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::DataSource.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}

// 导出便捷类型
pub use column_metadata::Entity as ColumnMetadataEntity;
pub use datasource::Entity as DataSourceEntity;
pub use schema_metadata::Entity as SchemaMetadataEntity;
pub use sync_history::Entity as SyncHistoryEntity;
pub use table_metadata::Entity as TableMetadataEntity;
